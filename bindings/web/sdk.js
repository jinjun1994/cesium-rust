import {attachControls} from './controls.js';
import {hydrateImages} from './resources.js';
import init, { attach_canvas, bingMetadataUrl } from './pkg/cesium_viewer.js';
const MAX_BYTES = 64 * 1024 * 1024;
async function boundedFetch(url, signal, maxBytes = MAX_BYTES, headers = {}, retries = 2) {
  for (let attempt = 0; ; attempt++) {
    try {
      const response = await fetch(url, { signal, credentials: 'omit', redirect: 'error', headers });
      if (!response.ok) {
        if (response.status >= 500 && attempt < retries && !signal?.aborted) {
          await new Promise(r => setTimeout(r, 150 * (attempt + 1)));
          continue;
        }
        const err = new Error(`HTTP ${response.status}`);
        err.status = response.status;
        const ra = response.headers.get('retry-after');
        if (ra) {
          const sec = Number(ra);
          if (Number.isFinite(sec) && sec > 0) err.retryAfterMs = sec * 1000;
        }
        throw err;
      }
      if (Number(response.headers.get('content-length')) > maxBytes) throw new Error('Input byte limit');
      if (!response.body) throw new Error('Streaming response body unavailable');
      const reader = response.body.getReader(); const chunks = []; let size = 0;
      try {
        while (true) {
          const {done, value} = await reader.read(); if (done) break;
          size += value.byteLength; if (size > maxBytes) throw new Error('Input byte limit');
          chunks.push(value);
        }
      } catch (e) { await reader.cancel().catch(() => {}); throw e; }
      finally { reader.releaseLock(); }
      const bytes = new Uint8Array(size); let offset = 0;
      for (const chunk of chunks) { bytes.set(chunk, offset); offset += chunk.byteLength; }
      return bytes;
    } catch (e) {
      if (e?.name === 'AbortError' || signal?.aborted || attempt >= retries || /^HTTP 4\d\d$/.test(e?.message || '') || e?.message === 'Input byte limit') {
        throw e;
      }
      await new Promise(r => setTimeout(r, 150 * (attempt + 1)));
    }
  }
}

async function maybeExpandImplicitTileset(bytes, baseUrl, headers, signal) {
  if (!bytes || bytes.length === 0 || bytes[0] !== 123) return bytes;
  let json;
  try {
    json = JSON.parse(new TextDecoder().decode(bytes));
  } catch {
    return bytes;
  }
  const root = json && json.root;
  if (!root) return bytes;

  const expandImplicitNode = async (node) => {
    const imp = node && (node.implicitTiling || (node.extensions && node.extensions['3DTILES_implicit_tiling']));
    if (!imp || !imp.subtrees || !imp.subtrees.uri) {
      if (Array.isArray(node.children)) {
        let changed = false;
        const nextChildren = [];
        for (const ch of node.children) {
          const ex = await expandImplicitNode(ch);
          if (ex !== ch) changed = true;
          nextChildren.push(ex);
        }
        if (changed) {
          node.children = nextChildren;
          return node;
        }
      }
      return node;
    }

    const scheme = imp.subdivisionScheme === 'OCTREE' ? 'OCTREE' : 'QUADTREE';
    const dim = scheme === 'OCTREE' ? 3 : 2;
    const subtreeLevels = Math.max(1, Number(imp.subtreeLevels || 1));
    const availLevels = Number(imp.availableLevels || subtreeLevels);
    const subtreeTpl = imp.subtrees.uri;
    const contentTpl = (node.content && (node.content.uri || node.content.url)) || (node.contents && node.contents[0] && node.contents[0].uri) || '';
    if (!contentTpl) return node;

    const resolveTpl = (tpl, l, x, y, z) => {
      const s = tpl.replace(/\{level\}/g, String(l)).replace(/\{x\}/g, String(x)).replace(/\{y\}/g, String(y)).replace(/\{z\}/g, String(z));
      return new URL(s, baseUrl).href;
    };
    const parseSubtree = (buf) => {
      if (buf.length >= 24 && buf[0] === 115 && buf[1] === 117 && buf[2] === 98 && buf[3] === 116) {
        const dv = new DataView(buf.buffer, buf.byteOffset, buf.byteLength);
        const jLen = Number(dv.getBigUint64(8, true));
        const jEnd = 24 + jLen;
        return {
          json: JSON.parse(new TextDecoder().decode(buf.subarray(24, jEnd))),
          bin: buf.subarray(jEnd),
        };
      }
      return { json: JSON.parse(new TextDecoder().decode(buf)), bin: new Uint8Array(0) };
    };
    const morton2 = (x, y) => {
      let r = 0;
      for (let i = 0; i < 16; i++) r |= ((x >> i) & 1) << (2 * i) | ((y >> i) & 1) << (2 * i + 1);
      return r >>> 0;
    };
    const morton3 = (x, y, z) => {
      let r = 0;
      for (let i = 0; i < 10; i++) r |= ((x >> i) & 1) << (3 * i) | ((y >> i) & 1) << (3 * i + 1) | ((z >> i) & 1) << (3 * i + 2);
      return r >>> 0;
    };
    const levelOffset = (l) => (dim === 3 ? ((1 << (3 * l)) - 1) / 7 : ((1 << (2 * l)) - 1) / 3);
    const isAvail = (avail, idx, sJson, sBin) => {
      if (!avail) return false;
      if (avail.constant !== undefined) return Boolean(avail.constant);
      const bvIdx = avail.bitstream !== undefined ? avail.bitstream : avail.bufferView;
      if (bvIdx === undefined) return false;
      const bv = sJson.bufferViews && sJson.bufferViews[bvIdx];
      if (!bv) return false;
      const byteOff = Number(bv.byteOffset || 0) + (idx >> 3);
      if (byteOff >= sBin.length) return false;
      return (sBin[byteOff] & (1 << (idx & 7))) !== 0;
    };
    const subBounds = (bv, dx, dy, dz) => {
      if (bv.region) {
        const [w, s, e, n, minH, maxH] = bv.region;
        const mw = (w + e) * 0.5, ms = (s + n) * 0.5, mh = (minH + maxH) * 0.5;
        return {
          region: [
            dx ? mw : w, dy ? ms : s, dx ? e : mw, dy ? n : ms,
            dim === 3 ? (dz ? mh : minH) : minH,
            dim === 3 ? (dz ? maxH : mh) : maxH,
          ],
        };
      }
      if (bv.box) {
        const b = bv.box.slice();
        const sx = dx ? 0.5 : -0.5, sy = dy ? 0.5 : -0.5, sz = dim === 3 ? (dz ? 0.5 : -0.5) : 0;
        for (let i = 0; i < 3; i++) {
          b[i] += sx * b[3 + i] + sy * b[6 + i] + (dim === 3 ? sz * b[9 + i] : 0);
          b[3 + i] *= 0.5;
          b[6 + i] *= 0.5;
          if (dim === 3) b[9 + i] *= 0.5;
        }
        return { box: b };
      }
      return bv;
    };

    let fetchedSubtrees = 0;
    const MAX_SUBTREES = 512;
    const queue = [];
    const expandSubtree = async (sl, sx, sy, sz, bv, err) => {
      if (fetchedSubtrees >= MAX_SUBTREES || sl >= availLevels) return null;
      fetchedSubtrees++;
      const sUrl = resolveTpl(subtreeTpl, sl, sx, sy, sz);
      let sub;
      try {
        const sBuf = await boundedFetch(sUrl, signal, MAX_BYTES, headers);
        sub = parseSubtree(sBuf);
      } catch {
        return null;
      }
      const cAvail = Array.isArray(sub.json.contentAvailability) ? sub.json.contentAvailability[0] : sub.json.contentAvailability;
      const buildNode = (rl, rx, ry, rz, nbv, nerr) => {
        const mIdx = dim === 3 ? morton3(rx, ry, rz) : morton2(rx, ry);
        const tIdx = levelOffset(rl) + mIdx;
        if (!isAvail(sub.json.tileAvailability, tIdx, sub.json, sub.bin)) return null;
        const gl = sl + rl, gx = (sx << rl) + rx, gy = (sy << rl) + ry, gz = dim === 3 ? (sz << rl) + rz : 0;
        const n = { boundingVolume: nbv, geometricError: nerr };
        if (isAvail(cAvail, tIdx, sub.json, sub.bin)) {
          n.content = { uri: resolveTpl(contentTpl, gl, gx, gy, gz) };
        }
        const children = [];
        if (rl + 1 < subtreeLevels) {
          for (let dz = 0; dz < (dim === 3 ? 2 : 1); dz++) {
            for (let dy = 0; dy < 2; dy++) {
              for (let dx = 0; dx < 2; dx++) {
                const ch = buildNode(rl + 1, rx * 2 + dx, ry * 2 + dy, rz * 2 + dz, subBounds(nbv, dx, dy, dz), nerr * 0.5);
                if (ch) children.push(ch);
              }
            }
          }
        } else if (sub.json.childSubtreeAvailability && gl + 1 < availLevels) {
          for (let dz = 0; dz < (dim === 3 ? 2 : 1); dz++) {
            for (let dy = 0; dy < 2; dy++) {
              for (let dx = 0; dx < 2; dx++) {
                const cx = rx * 2 + dx, cy = ry * 2 + dy, cz = rz * 2 + dz;
                const cm = dim === 3 ? morton3(cx, cy, cz) : morton2(cx, cy);
                if (isAvail(sub.json.childSubtreeAvailability, cm, sub.json, sub.bin)) {
                  queue.push({ parent: n, sl: gl + 1, sx: (sx << (rl + 1)) + cx, sy: (sy << (rl + 1)) + cy, sz: dim === 3 ? (sz << (rl + 1)) + cz : 0, bv: subBounds(nbv, dx, dy, dz), err: nerr * 0.5 });
                }
              }
            }
          }
        }
        if (children.length > 0) n.children = children;
        return n;
      };
      return buildNode(0, 0, 0, 0, bv, err);
    };

    const expanded = await expandSubtree(0, 0, 0, 0, node.boundingVolume, Number(node.geometricError || 0));
    if (!expanded) return node;
    while (queue.length > 0 && fetchedSubtrees < MAX_SUBTREES) {
      const batch = queue.splice(0, Math.min(24, MAX_SUBTREES - fetchedSubtrees));
      await Promise.all(batch.map(async (item) => {
        const subRoot = await expandSubtree(item.sl, item.sx, item.sy, item.sz, item.bv, item.err);
        if (subRoot) {
          if (!item.parent.children) item.parent.children = [];
          item.parent.children.push(subRoot);
        }
      }));
    }
    if (node.transform) {
      expanded.transform = node.transform;
    } else if (node.boundingVolume && node.boundingVolume.region && Math.abs(node.boundingVolume.region[5] - node.boundingVolume.region[4]) < 0.1) {
      const [w, s, e, n] = node.boundingVolume.region;
      const lon = (w + e) * 0.5, lat = (s + n) * 0.5, lift = 4.0;
      expanded.transform = [
        1, 0, 0, 0,
        0, 1, 0, 0,
        0, 0, 1, 0,
        Math.cos(lat) * Math.cos(lon) * lift,
        Math.cos(lat) * Math.sin(lon) * lift,
        Math.sin(lat) * lift,
        1,
      ];
    }
    if (node.refine) expanded.refine = node.refine;
    console.log('IMPLICIT_TILESET_EXPANDED:', fetchedSubtrees, 'subtrees');
    return expanded;
  };

  const expandedRoot = await expandImplicitNode(root);
  json.root = expandedRoot;
  return new TextEncoder().encode(JSON.stringify(json));
}
function uint8ArrayToBase64(bytes) {
  let binary = '';
  const chunk = 8192;
  for (let i = 0; i < bytes.length; i += chunk) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunk));
  }
  return btoa(binary);
}

function packGlb(gltf, binBytes) {
  const jsonText = JSON.stringify(gltf);
  const jsonBytes = new TextEncoder().encode(jsonText);
  const jsonPadding = (4 - (jsonBytes.byteLength % 4)) % 4;
  const jsonChunkLen = jsonBytes.byteLength + jsonPadding;
  const binPadding = binBytes ? (4 - (binBytes.byteLength % 4)) % 4 : 0;
  const binChunkLen = binBytes ? binBytes.byteLength + binPadding : 0;

  const totalLen = 12 + (8 + jsonChunkLen) + (binBytes ? (8 + binChunkLen) : 0);
  const glb = new Uint8Array(totalLen);
  const dv = new DataView(glb.buffer, glb.byteOffset, glb.byteLength);

  dv.setUint32(0, 0x46546C67, true);
  dv.setUint32(4, 2, true);
  dv.setUint32(8, totalLen, true);

  let offset = 12;
  dv.setUint32(offset, jsonChunkLen, true);
  dv.setUint32(offset + 4, 0x4E4F534A, true);
  offset += 8;
  glb.set(jsonBytes, offset);
  offset += jsonBytes.byteLength;
  for (let i = 0; i < jsonPadding; i++) glb[offset + i] = 0x20;
  offset += jsonPadding;

  if (binBytes) {
    dv.setUint32(offset, binChunkLen, true);
    dv.setUint32(offset + 4, 0x004E4942, true);
    offset += 8;
    glb.set(binBytes, offset);
    offset += binBytes.byteLength;
    for (let i = 0; i < binPadding; i++) glb[offset + i] = 0x00;
  }

  return glb;
}

let basisModulePromise = null;
async function getBasisModule() {
  if (!basisModulePromise) {
    basisModulePromise = (async () => {
      if (!globalThis.BASIS) {
        const res = await fetch('/bindings/web/thirdparty/basis_transcoder.js');
        if (!res.ok) throw Error(`basis_transcoder.js HTTP ${res.status}`);
        const code = await res.text();
        (0, eval)(code);
      }
      const mod = await globalThis.BASIS({
        locateFile: (file) => `/bindings/web/thirdparty/${file}`,
      });
      mod.initializeBasis();
      return mod;
    })();
  }
  return basisModulePromise;
}

async function transcodeKtx2ToPng(ktx2Bytes) {
  const mod = await getBasisModule();
  const ktx2File = new mod.KTX2File(ktx2Bytes);
  try {
    const w = ktx2File.getWidth();
    const h = ktx2File.getHeight();
    if (!(w > 0) || !(h > 0) || !ktx2File.startTranscoding()) {
      return null;
    }
    const fmt = mod.transcoder_texture_format.cTFRGBA32.value;
    const dstSize = ktx2File.getImageTranscodedSizeInBytes(0, 0, 0, fmt);
    const dst = new Uint8Array(dstSize);
    if (!ktx2File.transcodeImage(dst, 0, 0, 0, fmt, 0, -1, -1)) {
      return null;
    }
    const canvas = new OffscreenCanvas(w, h);
    const ctx = canvas.getContext('2d');
    const imgData = new ImageData(new Uint8ClampedArray(dst.buffer, dst.byteOffset, dst.byteLength), w, h);
    ctx.putImageData(imgData, 0, 0);
    const maxDim = 256;
    let outCanvas = canvas;
    if (w > maxDim || h > maxDim) {
      const scale = Math.min(maxDim / w, maxDim / h);
      const sw = Math.max(1, Math.round(w * scale));
      const sh = Math.max(1, Math.round(h * scale));
      outCanvas = new OffscreenCanvas(sw, sh);
      const octx = outCanvas.getContext('2d');
      octx.drawImage(canvas, 0, 0, sw, sh);
    }
    const blob = await outCanvas.convertToBlob({ type: 'image/png' });
    return new Uint8Array(await blob.arrayBuffer());
  } finally {
    ktx2File.close();
    ktx2File.delete();
  }
}

const externalImageCache = new Map();

async function resolveExternalImages(gltf, baseUrl, signal, headers) {
  if (!gltf.images || gltf.images.length === 0) return false;
  let modified = false;
  for (const img of gltf.images) {
    if (img.uri && !img.uri.startsWith('data:')) {
      try {
        const imgUrl = new URL(img.uri, baseUrl).href;
        let promise = externalImageCache.get(imgUrl);
        if (!promise) {
          promise = (async () => {
            let imgBytes = await boundedFetch(imgUrl, signal, MAX_BYTES, headers);
            if (!imgBytes) return null;
            let mime = 'image/jpeg';
            if (imgBytes.length >= 8 && imgBytes[0] === 0xAB && imgBytes[1] === 0x4B && imgBytes[2] === 0x54 && imgBytes[3] === 0x58) {
              mime = 'image/ktx2';
            } else if (imgBytes.length >= 8 && imgBytes[0] === 0x89 && imgBytes[1] === 0x50 && imgBytes[2] === 0x4E && imgBytes[3] === 0x47) {
              mime = 'image/png';
            } else if (imgBytes.length >= 3 && imgBytes[0] === 0xFF && imgBytes[1] === 0xD8 && imgBytes[2] === 0xFF) {
              mime = 'image/jpeg';
            } else if (img.uri.toLowerCase().includes('.png')) {
              mime = 'image/png';
            } else if (img.uri.toLowerCase().includes('.ktx2')) {
              mime = 'image/ktx2';
            }
            if (mime === 'image/ktx2') {
              try {
                const pngBytes = await transcodeKtx2ToPng(imgBytes);
                if (pngBytes) {
                  imgBytes = pngBytes;
                  mime = 'image/png';
                }
              } catch (e) {
                console.warn('KTX2 transcode failed:', img.uri, e);
              }
            }
            const b64 = uint8ArrayToBase64(imgBytes);
            return `data:${mime};base64,${b64}`;
          })();
          externalImageCache.set(imgUrl, promise);
        }
        const dataUri = await promise;
        if (dataUri) {
          img.uri = dataUri;
          modified = true;
        } else {
          externalImageCache.delete(imgUrl);
        }
      } catch (e) {
        console.warn('Failed to resolve external image in tile:', img.uri, e);
      }
    }
  }
  return modified;
}

async function resolveTileGltf(bytes, url, signal, headers) {
  if (!bytes || bytes.length === 0) return bytes;

  // Case 1: glTF JSON
  if (bytes[0] === 0x7b /* '{' */) {
    try {
      const text = new TextDecoder().decode(bytes);
      if (text.includes('"asset"')) {
        const gltf = JSON.parse(text);
        const imagesModified = await resolveExternalImages(gltf, url, signal, headers);
        if (gltf.asset && gltf.buffers && gltf.buffers.length > 0 && gltf.buffers[0].uri) {
          let binBytes;
          if (gltf.buffers[0].uri.startsWith('data:')) {
            const parts = gltf.buffers[0].uri.split(';base64,');
            if (parts.length === 2) {
              const raw = atob(parts[1].trim());
              binBytes = new Uint8Array(raw.length);
              for (let i = 0; i < raw.length; i++) binBytes[i] = raw.charCodeAt(i);
            }
          } else {
            const binUrl = new URL(gltf.buffers[0].uri, url).href;
            binBytes = await boundedFetch(binUrl, signal, MAX_BYTES, headers);
          }
          if (binBytes) {
            delete gltf.buffers[0].uri;
            gltf.buffers[0].byteLength = binBytes.byteLength;
            return packGlb(gltf, binBytes);
          }
        } else if (imagesModified) {
          return new TextEncoder().encode(JSON.stringify(gltf));
        }
      }
    } catch (e) {
      console.error('RESOLVE_TILE_GLTF_ERR:', e);
    }
    return bytes;
  }

  // Case 2: GLB binary (magic 0x46546C67 "glTF")
  if (bytes.length >= 20) {
    const dv = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    if (dv.getUint32(0, true) === 0x46546C67 /* 'glTF' */) {
      try {
        const jsonChunkLen = dv.getUint32(12, true);
        const jsonChunkType = dv.getUint32(16, true);
        if (jsonChunkType === 0x4E4F534A /* 'JSON' */) {
          const jsonBytes = bytes.subarray(20, 20 + jsonChunkLen);
          const gltf = JSON.parse(new TextDecoder().decode(jsonBytes));
          const imagesModified = await resolveExternalImages(gltf, url, signal, headers);
          if (imagesModified) {
            let binBytes = null;
            const binOffset = 20 + jsonChunkLen;
            if (bytes.byteLength >= binOffset + 8) {
              const binLen = dv.getUint32(binOffset, true);
              const binType = dv.getUint32(binOffset + 4, true);
              if (binType === 0x004E4942 /* 'BIN\0' */) {
                binBytes = bytes.subarray(binOffset + 8, binOffset + 8 + binLen);
              }
            }
            return packGlb(gltf, binBytes);
          }
        }
      } catch (e) {
        console.error('RESOLVE_TILE_GLB_ERR:', e);
      }
    }
  }

  return bytes;
}

/** Explicit-tree baseline. Decoding is currently on the main thread, not in Workers. */
export async function attachCanvas(canvas, {onPick = () => {}, onStatus = () => {}, onError = () => {}, onRenderError = () => {}, onCredits = () => {}, ionToken = '', terrain = true} = {}) {
  if (!navigator.gpu) throw new Error('WebGPU requires a supported browser and a secure context');
  await init(); let viewer = await attach_canvas(canvas);
  let epoch = 0, active = 0, imageryActive = 0, raf = 0, destroyed = false, pick = [-1,-1], lastPick = 'null';
  let resolutionScale=1,useBrowserRecommendedResolution=false;const preRenderCallbacks=new Set();
  let geoActive=0,czmlActive=0,entityImports=0,entityRevision=0,entityController=new AbortController();
  let imageActive=0;const imageWaiters=[];
  let terrainActive=0,terrainEpoch=0,terrainController=new AbortController();
  let terrainConfig=terrain ? {kind:"public"} : null;
  let terrainCompleted=0,terrainFailed=0;
  let terrainOptions={exaggeration:1,sse:8};
  let tileRequested=0,tileCompleted=0,tileFailed=0,tileErrors=[],tilesetHeaders={},tilesetHeadersMap={},tilesetQuery='',imageryHeaders={},imageryHeaderRules=[],imageryOverlayFetcher=null;
  let controller = new AbortController(); const cleanups = [];
  function invalidateEntities(){entityRevision++;entityController.abort();entityController=new AbortController();}
  async function imageFetch(url,signal,maxBytes){
    if(signal.aborted)throw new DOMException('Aborted','AbortError');
    await new Promise((resolve,reject)=>{
      const waiter={resolve,reject,signal,abort:null};
      const start=()=>{signal.removeEventListener('abort',waiter.abort);imageActive++;resolve();};waiter.start=start;
      waiter.abort=()=>{const i=imageWaiters.indexOf(waiter);if(i>=0)imageWaiters.splice(i,1);reject(new DOMException('Aborted','AbortError'));};
      if(imageActive<4)start();else{if(imageWaiters.length>=64){reject(Error('image request queue limit'));return;}imageWaiters.push(waiter);signal.addEventListener('abort',waiter.abort,{once:true});}
    });
    try{return await boundedFetch(url,signal,maxBytes);}finally{imageActive--;while(imageWaiters.length&&imageActive<4){const next=imageWaiters.shift();if(!next.signal.aborted)next.start();else next.abort();}}
  }
  async function importEntities(value,base,upsert,czml=false){
    if(destroyed)throw Error('viewer destroyed');if(entityImports+czmlActive>=4)throw Error('entity import concurrency limit');entityImports++;
    const generation=epoch,revision=entityRevision,signal=entityController.signal;
    try{
      if(typeof value==='string'){base=new URL(value,location.href).href;value=JSON.parse(new TextDecoder().decode(await boundedFetch(base,signal,8*1024*1024)));}
      const data=await hydrateImages(value,base||location.href,imageFetch,signal);
      if(destroyed||generation!==epoch||revision!==entityRevision)return false;
      const bytes=new TextEncoder().encode(JSON.stringify(data));if(czml)viewer.loadCzml(bytes);else if(upsert)viewer.upsertEntities(bytes);else viewer.setEntities(bytes);return true;
    }catch(e){if(destroyed||generation!==epoch||revision!==entityRevision||e?.name==='AbortError')return false;throw e;}finally{entityImports--;}
  }
  async function importPrimitives(value,base=location.href){
    if(destroyed)throw Error('viewer destroyed');if(entityImports+czmlActive>=4)throw Error('primitive import concurrency limit');entityImports++;
    const generation=epoch,revision=entityRevision,signal=entityController.signal;
    try{if(typeof value==='string'){base=new URL(value,location.href).href;value=JSON.parse(new TextDecoder().decode(await boundedFetch(base,signal,8*1024*1024)));}
      value=await hydrateImages(value,base,imageFetch,signal);
      if(destroyed||generation!==epoch||revision!==entityRevision)return false;
      const bytes=new TextEncoder().encode(JSON.stringify(value));if(bytes.length>8*1024*1024)throw Error('primitive input limit');viewer.setPrimitiveInstances(bytes);return true;
    }catch(e){if(destroyed||generation!==epoch||revision!==entityRevision||e?.name==='AbortError')return false;throw e;}finally{entityImports--;}
  }
  function resize() {
    if (destroyed) return;
    const rect = canvas.getBoundingClientRect(); const dpr = useBrowserRecommendedResolution?1:(window.devicePixelRatio || 1);
    const w = Math.max(1,Math.round(rect.width * dpr * resolutionScale)), h = Math.max(1,Math.round(rect.height * dpr * resolutionScale));
    if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; viewer.resize(w,h); pick = [-1,-1]; }
  }
  const observer = new ResizeObserver(resize); observer.observe(canvas); cleanups.push(() => observer.disconnect()); resize();
  cleanups.push(attachControls(canvas, {
    orbit:(dx,dy)=>viewer.orbit(dx,dy),zoom:delta=>viewer.zoom(delta),
    pick:(x,y)=>{pick=[x,y];},reset:()=>viewer.focusGlobe(),
    uiPointerMove:(x,y)=>{if(typeof viewer.uiPointerMove==='function')viewer.uiPointerMove(x,y);},
    uiPointerButton:(x,y,b,p)=>{if(typeof viewer.uiPointerButton==='function')viewer.uiPointerButton(x,y,b,p);},
    uiWantsPointer:()=>typeof viewer.uiWantsPointer==='function'&&viewer.uiWantsPointer(),
  }));
  function stream() {
    const budget = Math.max(0, 24 - active);
    if (!budget) return;
    for (const request of JSON.parse(viewer.takeRequests(budget))) {
      const generation=epoch; const signal=controller.signal; active++;tileRequested++;
      const headers = (request.tilesetIndex && tilesetHeadersMap[request.tilesetIndex]) || tilesetHeaders;
      const reqUrl = (!request.tilesetIndex && tilesetQuery && !request.url.includes('?')) ? `${request.url}${tilesetQuery}` : request.url;
      boundedFetch(reqUrl,signal,MAX_BYTES,headers).then(async bytes => {
        if (!destroyed && generation===epoch) {
          const resolved = await resolveTileGltf(bytes, reqUrl, signal, headers);
          viewer.submitTile(request.id, resolved);
          tileCompleted++;
        }
      }).catch(error => {
        if (!destroyed && generation===epoch && error?.name !== 'AbortError') {const msg=error?.message||String(error);console.log('TILE_REQ_FAILED:', request.id, request.url, msg);tileFailed++;tileErrors.push({id:request.id,error:msg});if(tileErrors.length>64)tileErrors.shift();viewer.failTile(request.id); onError(`Tile ${request.id}: ${msg}`); }
      }).finally(() => { if (generation===epoch) active--; });
    }
  }
  async function compositeOverlayTiles(baseBytes, overlayBytes) {
    try {
      const [baseBmp, ovBmp] = await Promise.all([
        createImageBitmap(new Blob([baseBytes])),
        createImageBitmap(new Blob([overlayBytes]))
      ]);
      const canvas = new OffscreenCanvas(baseBmp.width, baseBmp.height);
      const ctx = canvas.getContext('2d');
      ctx.drawImage(baseBmp, 0, 0);
      ctx.drawImage(ovBmp, 0, 0);
      baseBmp.close?.();
      ovBmp.close?.();
      const blob = await canvas.convertToBlob({ type: 'image/png' });
      return new Uint8Array(await blob.arrayBuffer());
    } catch {
      return baseBytes;
    }
  }
  function headersForImageryUrl(reqUrl) {
    for (const rule of imageryHeaderRules) {
      if (reqUrl.startsWith(rule.prefix)) return rule.headers;
    }
    return imageryHeaders;
  }
  let imageryCooldownUntil = 0;
  let imageryRateLimited = false;
  let imageryThrottle2d = false;
  async function fetchTileWithRetry(url, signal, maxBytes, headers) {
    for (let attempt = 0; attempt < 6; attempt++) {
      const waitCool = imageryCooldownUntil - Date.now();
      if (waitCool > 0 && !signal.aborted) {
        await new Promise((r) => setTimeout(r, Math.min(waitCool, 5000)));
      }
      if (signal.aborted) throw new DOMException('Aborted', 'AbortError');
      try {
        return await boundedFetch(url, signal, maxBytes, headers);
      } catch (err) {
        const is429 = err?.status === 429 || String(err?.message || err).includes('429');
        if (signal.aborted || !is429 || attempt === 5) throw err;
        imageryRateLimited = true;
        const backoff = err?.retryAfterMs || (800 * Math.pow(2, attempt) + Math.floor(Math.random() * 400));
        imageryCooldownUntil = Math.max(imageryCooldownUntil, Date.now() + Math.min(backoff, 10000));
        await new Promise((r) => setTimeout(r, Math.min(backoff, 10000)));
      }
    }
  }
  function streamImagery() {
    if (Date.now() < imageryCooldownUntil) return;
    const maxConc = (imageryOverlayFetcher || imageryThrottle2d || imageryRateLimited) ? 2 : 12;
    const limit = Math.max(0, maxConc - imageryActive);
    for (const request of JSON.parse(viewer.takeImageryRequests(limit))) {
      const generation=epoch; const signal=controller.signal; imageryActive++;
      const reqHeaders = headersForImageryUrl(request.url);
      const ovUrl = imageryOverlayFetcher ? imageryOverlayFetcher(request.url) : null;
      if (ovUrl) {
        Promise.all([
          fetchTileWithRetry(request.url, signal, 4*1024*1024, reqHeaders),
          fetchTileWithRetry(ovUrl, signal, 4*1024*1024, reqHeaders).catch(() => null)
        ]).then(async ([baseBytes, ovBytes]) => {
          if (!destroyed && generation===epoch) {
            if (ovBytes && ovBytes.length > 0) {
              const compBytes = await compositeOverlayTiles(baseBytes, ovBytes);
              viewer.submitImagery(request.id, compBytes);
            } else {
              viewer.submitImagery(request.id, baseBytes);
            }
          }
        }).catch(error => {
          if (!destroyed && generation===epoch && error?.name!=='AbortError') {
            viewer.failImagery(request.id); onError(`Imagery ${request.id}: ${error?.message || error || 'request/decode failed'}`);
          }
        }).finally(() => {if(generation===epoch)imageryActive--;});
      } else {
        fetchTileWithRetry(request.url,signal,4*1024*1024,reqHeaders).then(bytes => {
          if (!destroyed && generation===epoch) viewer.submitImagery(request.id,bytes);
        }).catch(error => {
          if (!destroyed && generation===epoch && error?.name!=='AbortError') {
            viewer.failImagery(request.id); onError(`Imagery ${request.id}: ${error?.message || error || 'request/decode failed'}`);
          }
        }).finally(() => {if(generation===epoch)imageryActive--;});
      }
    }
  }
  function credits(){onCredits([viewer.imageryCredits,viewer.terrainCredits||''].filter(Boolean).join(' · '));}
  function invalidateTerrain(){viewer.cancelTerrainRequests();terrainEpoch++;terrainController.abort();terrainController=new AbortController();terrainActive=0;terrainCompleted=0;terrainFailed=0;}
  function applyTerrain(){
    if(!terrainConfig){viewer.clearTerrain();return;}
    if(terrainConfig.kind==='public')viewer.setPublicTerrain();
    else if(terrainConfig.kind==='terrarium')viewer.setTerrariumTerrain(terrainConfig.template,terrainConfig.maxLevel);
    else viewer.setTerrainLayer(terrainConfig.bytes,terrainConfig.source,terrainConfig.authorization||'');
    viewer.setTerrainOptions(terrainOptions.exaggeration,terrainOptions.sse);credits();
  }
  function formatError(error, fallback = 'request/decode failed') {
    if (error && typeof error === 'object' && error.message) return String(error.message);
    if (typeof error === 'string') return error || fallback;
    if (error != null) {
      const s = String(error);
      if (s && s !== 'undefined') return s;
    }
    return fallback;
  }
  function streamTerrain(){
    for(const request of JSON.parse(viewer.takeTerrainRequests(12-terrainActive))){
      const generation=terrainEpoch,sourceGeneration=epoch,signal=terrainController.signal;terrainActive++;
      const headers={Accept:request.accept};if(request.authorization)headers.Authorization=request.authorization;
      boundedFetch(request.url,signal,8*1024*1024,headers).then(bytes=>{
        if(!destroyed&&generation===terrainEpoch&&sourceGeneration===epoch){
          try{
            viewer.submitTerrain(request.id,bytes);
            terrainCompleted++;
          }catch(submitErr){
            const msg=formatError(submitErr,'terrain decode/submit failed');
            if(msg.includes('stale terrain response'))return;
            terrainFailed++;
            const permanent=!msg.includes('terrain cache budget');
            viewer.failTerrain(request.id,permanent);
            onError(`Terrain ${request.id}: ${msg}`);
          }
        }
      }).catch(error=>{
        if(!destroyed&&generation===terrainEpoch&&sourceGeneration===epoch&&error?.name!=='AbortError'){
          const msg=formatError(error);
          const permanent=/^HTTP 4\d\d$/.test(msg)||msg==='Input byte limit';
          terrainFailed++;
          viewer.failTerrain(request.id,permanent);
          onError(`Terrain ${request.id}: ${msg}`);
        }
      }).finally(()=>{if(generation===terrainEpoch)terrainActive--;});
    }
  }
  async function loadTerrain(url){
    if(destroyed)throw Error('viewer destroyed');invalidateTerrain();const generation=terrainEpoch;
    const absolute=new URL(url,location.href).href;
    try{const bytes=await boundedFetch(absolute,terrainController.signal,1024*1024,{Accept:'application/json'});
      if(destroyed||generation!==terrainEpoch)return false;
      invalidateTerrain();viewer.setTerrainLayer(bytes,absolute,'');viewer.setTerrainOptions(terrainOptions.exaggeration,terrainOptions.sse);terrainConfig={kind:'layer',bytes,source:absolute};credits();return true;
    }catch(error){if(destroyed||generation!==terrainEpoch||error?.name==='AbortError')return false;throw error;}
  }
  async function loadWorldTerrain(token, assetId = 1){
    if(!token?.trim())throw Error('需要 Cesium ion access token');if(destroyed)throw Error('viewer destroyed');
    invalidateTerrain();const generation=terrainEpoch,signal=terrainController.signal;
    try{const url=new URL(`https://api.cesium.com/v1/assets/${assetId}/endpoint`);url.searchParams.set('access_token',token);
      const endpoint=JSON.parse(new TextDecoder().decode(await boundedFetch(url.href,signal,1024*1024)));
      if(destroyed||generation!==terrainEpoch)return false;
      if(endpoint.type!=='TERRAIN'||typeof endpoint.accessToken!=='string'||!endpoint.accessToken||endpoint.accessToken.length>8192||/[\r\n]/.test(endpoint.accessToken))throw Error('terrain endpoint');
      const base=new URL(endpoint.url);if(!['https:','http:'].includes(base.protocol)||base.username||base.password)throw Error('terrain endpoint');
      const source=new URL('layer.json',base).href,authorization='Bearer '+endpoint.accessToken;
      const bytes=await boundedFetch(source,signal,1024*1024,{Accept:'application/json',Authorization:authorization});
      if(destroyed||generation!==terrainEpoch)return false;
      invalidateTerrain();viewer.setTerrainLayer(bytes,source,authorization);viewer.setTerrainOptions(terrainOptions.exaggeration,terrainOptions.sse);terrainConfig={kind:'layer',bytes,source,authorization};credits();return true;
    }catch(error){if(destroyed||generation!==terrainEpoch||error?.name==='AbortError')return false;throw Error('全球地形初始化失败，请检查 ion token、地形权限和网络');}
  }
  function setNaturalEarth() {
    viewer.setImageryTemplate('https://cesium.com/downloads/cesiumjs/releases/1.146/Build/Cesium/Assets/Textures/NaturalEarthII/{z}/{x}/{reverseY}.jpg',true,2,'Natural Earth II · Cesium sample imagery');
    credits();
  }
  async function loadWorldImagery(token) {
    if (!token?.trim()) throw new Error('需要 Cesium ion access token');
    invalidate(); imageryHeaders={}; viewer.showGlobe();applyTerrain(); const generation=epoch, signal=controller.signal;
    try {
      const url=new URL('https://api.cesium.com/v1/assets/2/endpoint');url.searchParams.set('access_token',token);
      const endpoint=new TextDecoder().decode(await boundedFetch(url.href,signal,1024*1024));
      if(destroyed || generation!==epoch)return;
      const metadata=new TextDecoder().decode(await boundedFetch(bingMetadataUrl(endpoint),signal,1024*1024));
      if(destroyed || generation!==epoch)return;
      viewer.setWorldImagery(endpoint,metadata);credits();
    } catch(error) {
      if(error?.name==='AbortError' || generation!==epoch || destroyed)return;
      throw new Error('默认全球影像初始化失败，请检查 ion token、访问权限和网络');
    }
  }
  async function resolveIonImagerySource(assetId, token, signal) {
    if (!token?.trim()) throw new Error('需要 Cesium ion access token');
    const url=new URL(`https://api.cesium.com/v1/assets/${assetId}/endpoint`);url.searchParams.set('access_token',token);
    const ep=JSON.parse(new TextDecoder().decode(await boundedFetch(url.href,signal,1024*1024)));
    if(ep.type!=='IMAGERY')throw new Error(`Ion asset ${assetId} is not IMAGERY`);
    if(ep.externalType==='GOOGLE_2D_MAPS'&&ep.options){
      const {url:optUrl,session,key}=ep.options;
      const base=(optUrl||'https://assets.ion.cesium.com/proxy/'+assetId).replace(/\/?$/,'/');
      const template=`${base}v1/2dtiles/{z}/{x}/{y}?session=${encodeURIComponent(session)}&key=${encodeURIComponent(key)}`;
      return {kind:'template',template,geographic:false,maxLevel:20,credit:`Google 2D Maps ${assetId}`,headers:{},prefix:base};
    }
    if(ep.externalType==='AZURE_MAPS'&&ep.options){
      const {url:optUrl,tilesetId}=ep.options;
      const subKey=ep.options['subscription-key'];
      const base=(optUrl||'https://assets.ion.cesium.com/proxy/'+assetId).replace(/\/?$/,'/');
      const template=`${base}map/tile?api-version=2024-04-01&tilesetId=${tilesetId}&subscription-key=${encodeURIComponent(subKey)}&zoom={z}&x={x}&y={y}`;
      return {kind:'template',template,geographic:false,maxLevel:20,credit:`Azure Maps ${assetId}`,headers:{},prefix:base};
    }
    if(ep.externalType==='BING'){
      const epStr=JSON.stringify(ep);
      const metadata=new TextDecoder().decode(await boundedFetch(bingMetadataUrl(epStr),signal,1024*1024));
      const res=JSON.parse(metadata)?.resourceSets?.[0]?.resources?.[0];
      const sub=res?.imageUrlSubdomains?.[0]||'t0';
      let template=(res?.imageUrl||'').replace('{subdomain}',sub).replace('{culture}',ep.options?.culture||'en-US').replace(/^http:/,'https:');
      if(template&&!template.includes('n=z'))template+=template.includes('?')?'&n=z':'?n=z';
      return {kind:'bing',epStr,metadata,template,geographic:false,maxLevel:Math.min(20,res?.zoomMax||19),credit:`Bing Maps ${assetId}`,headers:{},prefix:''};
    }
    if(!ep.url)throw new Error(`Ion asset ${assetId} has no url`);
    const prefix=ep.url.replace(/\/?$/,'/');
    const headers=ep.accessToken?{Authorization:`Bearer ${ep.accessToken}`}:{};
    const xml=new TextDecoder().decode(await boundedFetch(new URL('tilemapresource.xml',ep.url).href,signal,1024*1024,headers));
    const geographic=/profile\s*=\s*["']geodetic["']/i.test(xml);
    const ext=(xml.match(/<TileFormat[^>]*extension\s*=\s*["']([^"']+)["']/i)||[])[1]||'png';
    const orders=[...xml.matchAll(/<TileSet[^>]*order\s*=\s*["'](\d+)["']/gi)].map(m=>Number(m[1]));
    const maxLevel=Math.min(20,orders.length?Math.max(...orders):18);
    return {kind:'template',template:`${prefix}{z}/{x}/{reverseY}.${ext}`,geographic,maxLevel,credit:`Cesium ion ${assetId}`,headers,prefix};
  }
  async function loadIonImagery(assetId, token, options = {}) {
    if (!token?.trim()) throw new Error('需要 Cesium ion access token');
    invalidate(); imageryHeaders={}; viewer.showGlobe(); applyTerrain(); const generation=epoch, signal=controller.signal;
    if (options?.overlayLayerType) {
      const satUrl = new URL(`https://api.cesium.com/v1/assets/3830183/endpoint`);
      satUrl.searchParams.set('access_token', token);
      const ovUrl = new URL(`https://api.cesium.com/v1/assets/3830184/endpoint`);
      ovUrl.searchParams.set('access_token', token);
      const ovOpts = { mapType: 'satellite', overlay: true, layerTypes: [options?.overlayLayerType || 'layerStreetview'] };
      if (options?.styles) ovOpts.styles = options.styles;
      ovUrl.searchParams.set('options', JSON.stringify(ovOpts));
      const [satRes, ovRes] = await Promise.all([
        boundedFetch(satUrl.href, signal, 1024*1024),
        boundedFetch(ovUrl.href, signal, 1024*1024)
      ]);
      if (destroyed || generation !== epoch) return;
      const satEp = JSON.parse(new TextDecoder().decode(satRes));
      const ovEp = JSON.parse(new TextDecoder().decode(ovRes));
      if (satEp?.options && ovEp?.options) {
        const satBase = (satEp.options.url || 'https://assets.ion.cesium.com/proxy/3830183').replace(/\/?$/, '/');
        const ovBase = (ovEp.options.url || 'https://assets.ion.cesium.com/proxy/3830184').replace(/\/?$/, '/');
        const satTmpl = `${satBase}v1/2dtiles/{z}/{x}/{y}?session=${encodeURIComponent(satEp.options.session)}&key=${encodeURIComponent(satEp.options.key)}`;
        const ovTmpl = `${ovBase}v1/2dtiles/{z}/{x}/{y}?session=${encodeURIComponent(ovEp.options.session)}&key=${encodeURIComponent(ovEp.options.key)}`;
        imageryOverlayFetcher = (url) => {
          const m = url.match(/v1\/2dtiles\/(\d+\/\d+\/\d+)/);
          return m ? ovTmpl.replace('{z}/{x}/{y}', m[1]) : null;
        };
        imageryHeaders = {};
        viewer.setImageryTemplate(satTmpl, false, 20, `Google Street View 3830184`);
        credits();
        return;
      }
    }
    const src=await resolveIonImagerySource(assetId,token,signal);
    if(destroyed || generation!==epoch)return;
    if(src.kind==='bing'){
      imageryHeaders={};
      viewer.setWorldImagery(src.epStr,src.metadata);
      credits();
      return;
    }
    imageryHeaders=src.headers;
    imageryThrottle2d = src.template.includes('2dtiles');
    viewer.setImageryTemplate(src.template,src.geographic,src.maxLevel,src.credit);
    credits();
  }
  setNaturalEarth();applyTerrain();
  if(ionToken)loadWorldImagery(ionToken).catch(error=>onError(formatError(error)));
  let previousFrame;
  function frame(timestamp) {
    raf=0;
    if (destroyed) return;
    try {
      const elapsed=Number.isFinite(timestamp)&&Number.isFinite(previousFrame)?Math.min(1,Math.max(0,(timestamp-previousFrame)/1000)):0;previousFrame=timestamp;
      viewer.advanceTime(elapsed);
      resize(); for(const callback of [...preRenderCallbacks])callback(scene,JSON.parse(viewer.clockState).currentTime); viewer.renderFrame(...pick); pick=[-1,-1]; stream(); streamImagery(); streamTerrain();
      const result=viewer.lastPick; if (result!==lastPick) { lastPick=result; onPick(JSON.parse(result)); }
      onStatus(viewer.stats); raf=requestAnimationFrame(frame);
    } catch (e) { onError(e?.message || String(e)); onRenderError(e?.message || String(e)); }
  }
  raf=requestAnimationFrame(frame);
  function invalidate() { viewer.cameraCommand?.(JSON.stringify({type:"cancelFlight"}));viewer.cameraCommand?.(JSON.stringify({type:"stopTracking"}));invalidateEntities();invalidateTerrain();imageryOverlayFetcher=null;imageryCooldownUntil=0;imageryRateLimited=false;imageryThrottle2d=false;epoch++;viewer.cancelRequests(); controller.abort(); controller=new AbortController(); active=0;imageryActive=0;tileRequested=0;tileCompleted=0;tileFailed=0;tileErrors=[];pick=[-1,-1]; }
  const scene={
    preRender:{addEventListener(callback){if(destroyed)throw Error('viewer destroyed');if(typeof callback!=='function')throw Error('callback required');preRenderCallbacks.add(callback);return()=>preRenderCallbacks.delete(callback);},removeEventListener(callback){return preRenderCallbacks.delete(callback);},get numberOfListeners(){return preRenderCallbacks.size;}},
    cartesianToCanvasCoordinates(position,result={}){if(destroyed)return undefined;const p=Array.isArray(position)?position:[position.x,position.y,position.z];const xy=JSON.parse(viewer.projectCartesian(JSON.stringify(p)));if(!xy)return undefined;const rect=canvas.getBoundingClientRect();result.x=xy[0]*rect.width/canvas.width;result.y=xy[1]*rect.height/canvas.height;return result;}
  };
  return {
    scene,
    setImageryTemplate(template,geographic=true,maxLevel=2,credit='Configured imagery') {
      if(destroyed)throw Error('viewer destroyed');const absolute=new URL(template,location.href);
      if(!['http:','https:'].includes(absolute.protocol)||absolute.username||absolute.password||absolute.href.length>4096)throw Error('imagery URL');
      invalidate();imageryHeaders={};if(typeof geographic!=='boolean'||!Number.isInteger(maxLevel)||maxLevel<0||maxLevel>20)throw Error('imagery options');
      const resolved=absolute.href.replace(/%7B(z|x|y|reverseY|quadkey|subdomain|culture)%7D/g,'{$1}');viewer.setImageryTemplate(resolved,geographic,maxLevel,credit);credits();
    },
    addImageryOverlay(template,geographic=true,maxLevel=10,credit='Overlay imagery',nearest=false,splitDirection=0,alpha=1,brightness=1) {
      if(destroyed)throw Error('viewer destroyed');const absolute=new URL(template,location.href);
      if(!['http:','https:'].includes(absolute.protocol)||absolute.username||absolute.password||absolute.href.length>4096)throw Error('imagery URL');
      if(typeof geographic!=='boolean'||!Number.isInteger(maxLevel)||maxLevel<0||maxLevel>20)throw Error('imagery options');
      const resolved=absolute.href.replace(/%7B(z|x|y|reverseY|quadkey|subdomain|culture)%7D/g,'{$1}');viewer.addImageryOverlay(resolved,geographic,maxLevel,credit,Boolean(nearest),Number(splitDirection)||0,Number(alpha??1),Number(brightness??1));credits();
    },
    async addIonImageryOverlay(assetId,token=ionToken,{nearest=false,splitDirection=0,alpha=1,brightness=1}={}) {
      if(destroyed)throw Error('viewer destroyed');const generation=epoch,signal=controller.signal;
      const src=await resolveIonImagerySource(assetId,token,signal);
      if(destroyed||generation!==epoch)return;
      if(src.prefix&&Object.keys(src.headers||{}).length>0){imageryHeaderRules.push({prefix:src.prefix,headers:src.headers});}
      viewer.addImageryOverlay(src.template,src.geographic,src.maxLevel,src.credit,Boolean(nearest),Number(splitDirection)||0,Number(alpha??1),Number(brightness??1));
      credits();
    },
    clearImageryOverlays(){if(!destroyed){imageryHeaderRules=[];viewer.clearImageryOverlays();}},
    useNaturalEarthImagery(){if(destroyed)throw Error('viewer destroyed');invalidate();imageryHeaders={};setNaturalEarth();},
    get resolutionScale(){return resolutionScale;},set resolutionScale(value){if(destroyed)throw Error('viewer destroyed');if(!Number.isFinite(value)||value<0.1||value>2)throw Error('resolutionScale must be finite in 0.1..2');resolutionScale=value;resize();},
    get useBrowserRecommendedResolution(){return useBrowserRecommendedResolution;},set useBrowserRecommendedResolution(value){if(destroyed)throw Error('viewer destroyed');if(typeof value!=='boolean')throw Error('boolean resolution mode required');useBrowserRecommendedResolution=value;resize();},
    async loadGroupedEntities(value){
      if(destroyed)throw Error('viewer destroyed');if(entityImports+czmlActive>=4)throw Error('grouped import concurrency limit');entityImports++;
      const generation=epoch,revision=entityRevision,signal=entityController.signal;
      try{if(typeof value==='string')value=JSON.parse(new TextDecoder().decode(await boundedFetch(new URL(value,location.href).href,signal,8*1024*1024)));
        if(destroyed||generation!==epoch||revision!==entityRevision)return false;
        const bytes=new TextEncoder().encode(JSON.stringify(value));if(bytes.length>8*1024*1024)throw Error('grouped input limit');viewer.setGroupedEntities(bytes);return true;
      }catch(e){if(destroyed||generation!==epoch||revision!==entityRevision||e?.name==='AbortError')return false;throw e;}finally{entityImports--;}
    },
    get entityGroups(){return destroyed?[]:JSON.parse(viewer.entityGroups);},showEntityGroup(id,show=true){return !destroyed&&viewer.showEntityGroup(id,show);},
    get cameraState() {return destroyed?null:JSON.parse(viewer.cameraState);},
    setSandcastleUi(caseId) { return !destroyed && typeof viewer.setSandcastleUi === 'function' ? viewer.setSandcastleUi(caseId || null) : false; },
    uiPointerMove(x, y) { if (!destroyed && typeof viewer.uiPointerMove === 'function') viewer.uiPointerMove(x, y); },
    uiPointerButton(x, y, button, pressed) { if (!destroyed && typeof viewer.uiPointerButton === 'function') viewer.uiPointerButton(x, y, button, pressed); },
    uiScroll(dx, dy) { if (!destroyed && typeof viewer.uiScroll === 'function') viewer.uiScroll(dx, dy); },
    uiWantsPointer() { return !destroyed && typeof viewer.uiWantsPointer === 'function' ? viewer.uiWantsPointer() : false; },
    zoomToEntities(ids=[]) {if(destroyed)throw Error('viewer destroyed');viewer.zoomToEntities(JSON.stringify(ids));return true;},
    setView(view) {if(destroyed)throw Error('viewer destroyed');viewer.cameraCommand(JSON.stringify({type:'setView',view}));},
    flyTo(view,{duration=3}={}) {if(destroyed)throw Error('viewer destroyed');viewer.cameraCommand(JSON.stringify({type:'flyTo',view,duration}));return JSON.parse(viewer.cameraState).flightId;},
    cancelFlight() {if(destroyed)return false;const active=JSON.parse(viewer.cameraState).flightStatus==='flying';viewer.cameraCommand(JSON.stringify({type:'cancelFlight'}));return active;},
    lookAt(targetDegrees,offset={}) {if(destroyed)throw Error('viewer destroyed');viewer.cameraCommand(JSON.stringify({type:'lookAt',targetDegrees,offset}));},
    lookOffset(offset={}) {if(destroyed)throw Error('viewer destroyed');viewer.cameraCommand(JSON.stringify({type:'lookOffset',offset}));},
    trackEntity(id,offset) {if(destroyed)throw Error('viewer destroyed');const cmd={type:'trackEntity',id};if(offset&&Object.keys(offset).length)cmd.offset=offset;viewer.cameraCommand(JSON.stringify(cmd));},
    stopTracking() {if(destroyed)return false;const active=!!JSON.parse(viewer.cameraState).trackedEntity;viewer.cameraCommand(JSON.stringify({type:'stopTracking'}));return active;},
    setEntities(entities) {if(destroyed)throw Error('viewer destroyed');invalidateEntities();const bytes=new TextEncoder().encode(JSON.stringify(entities));if(bytes.length>8*1024*1024)throw Error('entity input limit');viewer.setEntities(bytes);},
    upsertEntities(entities) {if(destroyed)throw Error('viewer destroyed');invalidateEntities();const bytes=new TextEncoder().encode(JSON.stringify(entities));if(bytes.length>8*1024*1024)throw Error('entity input limit');viewer.upsertEntities(bytes);},
    cancelEntityLoads(){if(!destroyed)invalidateEntities();},
    loadCzmlData(value,{baseUrl=location.href}={}) {return importEntities(value,baseUrl,false,true);},
    get maximumAliasedLineWidth(){return destroyed?0:viewer.maximumAliasedLineWidth;},
    loadPrimitiveInstances(value,{baseUrl=location.href}={}){return importPrimitives(value,baseUrl);},
    loadEntities(value,{baseUrl=location.href,upsert=false}={}) {return importEntities(value,baseUrl,upsert);},
    get entities() {return destroyed?[]:JSON.parse(viewer.entitySpecs);},
    showEntity(id,show=true) {return !destroyed&&viewer.showEntity(id,show);},
    loadCzmlBytes(bytes) {if(destroyed)throw Error('viewer destroyed');invalidateEntities();if(bytes.byteLength>8*1024*1024)throw Error('CZML input limit');viewer.loadCzml(bytes);},
    async loadCzml(url) {
      if(destroyed)throw Error('viewer destroyed');if(czmlActive+entityImports>=4)throw Error('CZML load concurrency limit');
      const generation=epoch,revision=entityRevision,signal=entityController.signal;czmlActive++;
      try{const base=new URL(url,location.href).href;const bytes=await boundedFetch(base,signal,8*1024*1024);if(destroyed||generation!==epoch||revision!==entityRevision)return false;const data=await hydrateImages(JSON.parse(new TextDecoder().decode(bytes)),base,imageFetch,signal);if(destroyed||generation!==epoch||revision!==entityRevision)return false;viewer.loadCzml(new TextEncoder().encode(JSON.stringify(data)));return true;}
      catch(error){if(destroyed||generation!==epoch||revision!==entityRevision||error?.name==='AbortError')return false;throw error;}
      finally{czmlActive--;}
    },
    get clock() {return JSON.parse(viewer.clockState);},
    setClock(options) {if(destroyed)throw Error('viewer destroyed');viewer.setClock(JSON.stringify({...JSON.parse(viewer.clockState),...options}));},
    removeEntity(id) {return viewer.removeEntity(id);},
    clearEntities() {if(!destroyed){invalidateEntities();viewer.clearEntities();}},
    clearTileset() {if(!destroyed){invalidate();tilesetHeaders={};tilesetHeadersMap={};tilesetQuery='';viewer.clearTileset();}},
    setTilesetStyle(style) {if(!destroyed)viewer.setTilesetStyle(style ? JSON.stringify(style) : null);},
    setEdgeDisplayMode(mode) {if(!destroyed && typeof viewer.setEdgeDisplayMode==='function')viewer.setEdgeDisplayMode(mode || 'SURFACES_ONLY');},
    setDebugColorizeTiles(enabled) {if(!destroyed && typeof viewer.setDebugColorizeTiles==='function')viewer.setDebugColorizeTiles(!!enabled);},
    setMaxSse(sse) {if(!destroyed && typeof viewer.setMaxSse==='function')viewer.setMaxSse(Number(sse));},
    setTilesetModelMatrix(matrix) {
      if (destroyed || typeof viewer.setTilesetModelMatrix !== 'function' || !matrix) return;
      let cols = null;
      if (Array.isArray(matrix) && matrix.length === 16) cols = matrix.map(Number);
      else if (Array.isArray(matrix.translation) && matrix.translation.length === 3) {
        const [x, y, z] = matrix.translation.map(Number);
        cols = [1,0,0,0, 0,1,0,0, 0,0,1,0, x,y,z,1];
      }
      if (cols) viewer.setTilesetModelMatrix(new Float64Array(cols));
    },
    getTilesetMetadata() {
      if (destroyed || typeof viewer.tilesetMetadata !== 'function') return null;
      const raw = viewer.tilesetMetadata();
      return typeof raw === 'string' ? JSON.parse(raw) : null;
    },
    setSplitPosition(pos) {if(!destroyed && typeof viewer.setSplitPosition==='function')viewer.setSplitPosition(Number(pos));},
    clearDrapeImagery() {if(!destroyed && typeof viewer.clearDrapeImagery==='function')viewer.clearDrapeImagery();},
    setDrapeImagery(westDeg, southDeg, eastDeg, northDeg, rgba, width, height) {
      if(!destroyed && typeof viewer.setDrapeImagery==='function') {
        viewer.setDrapeImagery(westDeg, southDeg, eastDeg, northDeg, rgba, width, height);
      }
    },
    async setIonDrapeImagery(assetId, token = ionToken, rect = {}) {
      if (destroyed || typeof viewer.setDrapeImagery !== 'function') return;
      const westDeg = Number(rect.west ?? -75.184);
      const southDeg = Number(rect.south ?? 39.959);
      const eastDeg = Number(rect.east ?? -75.174);
      const northDeg = Number(rect.north ?? 39.967);
      const zoom = Number(rect.zoom ?? 16);
      const epRes = await fetch(`https://api.cesium.com/v1/assets/${encodeURIComponent(assetId)}/endpoint?access_token=${encodeURIComponent(token)}`, { signal: controller.signal });
      if (!epRes.ok) throw Error(`Ion drape asset ${assetId}: HTTP ${epRes.status}`);
      const ep = await epRes.json();
      const lon2x = (lon, z) => Math.floor(((lon + 180) / 360) * (1 << z));
      const lat2y = (lat, z) => {
        const rad = (lat * Math.PI) / 180;
        return Math.floor(((1 - Math.log(Math.tan(rad) + 1 / Math.cos(rad)) / Math.PI) / 2) * (1 << z));
      };
      const x2lon = (x, z) => (x / (1 << z)) * 360 - 180;
      const y2lat = (y, z) => {
        const n = Math.PI - (2 * Math.PI * y) / (1 << z);
        return (180 / Math.PI) * Math.atan(0.5 * (Math.exp(n) - Math.exp(-n)));
      };
      const x0 = lon2x(westDeg, zoom), x1 = lon2x(eastDeg, zoom);
      const y0 = lat2y(northDeg, zoom), y1 = lat2y(southDeg, zoom);
      const cols = Math.min(6, Math.max(1, x1 - x0 + 1));
      const rows = Math.min(6, Math.max(1, y1 - y0 + 1));
      const tileSize = 256;
      const canvas = document.createElement('canvas');
      canvas.width = cols * tileSize;
      canvas.height = rows * tileSize;
      const ctx = canvas.getContext('2d');
      let tpl = ep.url || ep.options?.url || '';
      const key = ep.options?.key || '';
      const mapStyle = ep.options?.mapStyle || 'RoadOnDemand';
      const quadKey = (x, y, z) => {
        let q = '';
        for (let i = z; i > 0; i--) {
          let d = 0;
          const m = 1 << (i - 1);
          if ((x & m) !== 0) d += 1;
          if ((y & m) !== 0) d += 2;
          q += d;
        }
        return q;
      };
      let urlTemplate = tpl;
      if (ep.externalType === 'AZURE_MAPS' && ep.options) {
        const { url, tilesetId } = ep.options;
        const subKey = ep.options['subscription-key'];
        const base = (url || `https://assets.ion.cesium.com/proxy/${assetId}`).replace(/\/?$/, '/');
        urlTemplate = `${base}map/tile?api-version=2024-04-01&tilesetId=${tilesetId}&subscription-key=${encodeURIComponent(subKey)}&zoom={z}&x={x}&y={y}`;
      } else if (ep.type === 'BING' || ep.externalType === 'BING' || (ep.options?.url || '').includes('virtualearth.net')) {
        const layerParam = ep.options?.mapLayer ? `&mapLayer=${encodeURIComponent(ep.options.mapLayer)}` : '';
        const metaUrl = `https://dev.virtualearth.net/REST/v1/Imagery/Metadata/${encodeURIComponent(mapStyle)}?incl=ImageryProviders&uriScheme=https${layerParam}&key=${encodeURIComponent(key)}`;
        const metaRes = await fetch(metaUrl, { signal: controller.signal });
        if (metaRes.ok) {
          const meta = await metaRes.json();
          const res0 = meta?.resourceSets?.[0]?.resources?.[0];
          if (res0?.imageUrl) {
            urlTemplate = res0.imageUrl.replace('{subdomain}', res0.imageUrlSubdomains?.[0] || 't0');
          }
        }
      }
      const headers = ep.accessToken ? { Authorization: `Bearer ${ep.accessToken}` } : {};
      await Promise.all(Array.from({ length: cols * rows }, async (_, idx) => {
        const cx = idx % cols, cy = Math.floor(idx / cols);
        const tx = x0 + cx, ty = y0 + cy;
        let url = urlTemplate
          .replace('{quadkey}', quadKey(tx, ty, zoom))
          .replace('{z}', String(zoom))
          .replace('{x}', String(tx))
          .replace('{y}', String(ty))
          .replace('{s}', 't0')
          .replace('{culture}', 'en-US');
        const res = await fetch(url, { headers, signal: controller.signal });
        if (!res.ok) return;
        const blob = await res.blob();
        const bmp = await createImageBitmap(blob);
        ctx.drawImage(bmp, cx * tileSize, cy * tileSize, tileSize, tileSize);
      }));
      const imgData = ctx.getImageData(0, 0, canvas.width, canvas.height);
      viewer.setDrapeImagery(
        x2lon(x0, zoom),
        y2lat(y0 + rows, zoom),
        x2lon(x0 + cols, zoom),
        y2lat(y0, zoom),
        new Uint8Array(imgData.data.buffer),
        canvas.width,
        canvas.height,
      );
    },
    setTilesetSplitDirection(dir) {
      if(destroyed || typeof viewer.setTilesetSplitDirection!=='function') return;
      const d = dir === 'LEFT' || dir === -1 ? -1 : (dir === 'RIGHT' || dir === 1 ? 1 : 0);
      viewer.setTilesetSplitDirection(d);
    },
    async loadITwinRealityTileset(iTwinId, realityDataId, shareKey) {
      if (destroyed) throw Error('viewer destroyed');
      invalidate();
      const generation = epoch;
      const hdrs = { Authorization: `Basic ${shareKey}`, Accept: 'application/vnd.bentley.itwin-platform.v1+json' };
      const metaResp = await fetch(`https://api.bentley.com/reality-management/reality-data/${encodeURIComponent(realityDataId)}?iTwinId=${encodeURIComponent(iTwinId)}`, { headers: hdrs, signal: controller.signal });
      if (!metaResp.ok) throw Error(`iTwin metadata HTTP ${metaResp.status}`);
      const metaJson = await metaResp.json();
      const rootDoc = metaJson?.realityData?.rootDocument;
      if (!rootDoc) throw Error('iTwin metadata missing rootDocument');
      const accResp = await fetch(`https://api.bentley.com/reality-management/reality-data/${encodeURIComponent(realityDataId)}/readaccess?iTwinId=${encodeURIComponent(iTwinId)}`, { headers: hdrs, signal: controller.signal });
      if (!accResp.ok) throw Error(`iTwin readaccess HTTP ${accResp.status}`);
      const accJson = await accResp.json();
      const containerUrl = accJson?._links?.containerUrl?.href;
      if (!containerUrl) throw Error('iTwin readaccess missing containerUrl');
      const tilesetUrl = new URL(containerUrl);
      tilesetUrl.pathname = `${tilesetUrl.pathname.replace(/\/$/, '')}/${String(rootDoc).replace(/^\//, '')}`;
      const bytes = await boundedFetch(tilesetUrl.toString(), controller.signal);
      if (destroyed || epoch !== generation) return;
      tilesetHeaders = {};
      tilesetHeadersMap = {};
      tilesetQuery = tilesetUrl.search || '';
      viewer.loadTileset(bytes, tilesetUrl.toString());
      applyTerrain();
      if (!raf) raf = requestAnimationFrame(frame);
    },
    async loadIonTileset(assetId, token = ionToken) {
      if (destroyed) throw Error('viewer destroyed');
      if (!token) throw Error('Cesium Ion token required');
      const generation = epoch;
      const endpointRes = await boundedFetch(`https://api.cesium.com/v1/assets/${encodeURIComponent(assetId)}/endpoint?access_token=${encodeURIComponent(token)}`, controller.signal, 1024 * 1024);
      const endpoint = JSON.parse(new TextDecoder().decode(endpointRes));
      const url = endpoint?.url || endpoint?.options?.url;
      if (!endpoint || !url) throw Error(`Ion asset ${assetId}: missing endpoint URL`);
      const headers = endpoint.accessToken ? { Authorization: `Bearer ${endpoint.accessToken}` } : {};
      const rawBytes = await boundedFetch(url, controller.signal, MAX_BYTES, headers);
      const bytes = await maybeExpandImplicitTileset(rawBytes, url, headers, controller.signal);
      if (destroyed || generation !== epoch) return;
      invalidate();
      tilesetHeaders = headers;
      tilesetHeadersMap = {};
      tilesetQuery = '';
      viewer.loadTileset(bytes, url);
      applyTerrain();
    },
    async addIonTileset(assetId, token = ionToken, options = {}) {
      if (destroyed) throw Error('viewer destroyed');
      if (!token) throw Error('Cesium Ion token required');
      const generation = epoch;
      const endpointRes = await boundedFetch(`https://api.cesium.com/v1/assets/${encodeURIComponent(assetId)}/endpoint?access_token=${encodeURIComponent(token)}`, controller.signal, 1024 * 1024);
      const endpoint = JSON.parse(new TextDecoder().decode(endpointRes));
      const url = endpoint?.url || endpoint?.options?.url;
      if (!endpoint || !url) throw Error(`Ion asset ${assetId}: missing endpoint URL`);
      const headers = endpoint.accessToken ? { Authorization: `Bearer ${endpoint.accessToken}` } : {};
      const rawBytes = await boundedFetch(url, controller.signal, MAX_BYTES, headers);
      const bytes = await maybeExpandImplicitTileset(rawBytes, url, headers, controller.signal);
      if (destroyed || generation !== epoch) return;
      const tsIdx = viewer.addTileset(bytes, url, Boolean(options.clip));
      tilesetHeadersMap[tsIdx] = headers;
      if (options.style) {
        viewer.setExtraTilesetStyle(tsIdx, JSON.stringify(options.style));
      }
      if (options.splitDirection != null && typeof viewer.setExtraTilesetSplitDirection === 'function') {
        const d = options.splitDirection === 'LEFT' || options.splitDirection === -1 ? -1 : (options.splitDirection === 'RIGHT' || options.splitDirection === 1 ? 1 : 0);
        viewer.setExtraTilesetSplitDirection(tsIdx, d);
      }
      if (options.classification && typeof viewer.setExtraTilesetClassification === 'function') {
        viewer.setExtraTilesetClassification(tsIdx, true);
      }
      if (!raf) raf = requestAnimationFrame(frame);
      return tsIdx;
    },
    async addTilesetUrl(url, options = {}) {
      if (destroyed) throw Error('viewer destroyed');
      const generation = epoch;
      const absolute = new URL(url, location.href).href;
      const bytes = await boundedFetch(absolute, controller.signal, MAX_BYTES);
      if (destroyed || generation !== epoch) return;
      const tsIdx = viewer.addTileset(bytes, absolute, Boolean(options.clip));
      if (options.style) {
        viewer.setExtraTilesetStyle(tsIdx, JSON.stringify(options.style));
      }
      if (options.splitDirection != null && typeof viewer.setExtraTilesetSplitDirection === 'function') {
        const d = options.splitDirection === 'LEFT' || options.splitDirection === -1 ? -1 : (options.splitDirection === 'RIGHT' || options.splitDirection === 1 ? 1 : 0);
        viewer.setExtraTilesetSplitDirection(tsIdx, d);
      }
      if (options.classification && typeof viewer.setExtraTilesetClassification === 'function') {
        viewer.setExtraTilesetClassification(tsIdx, true);
      }
      if (!raf) raf = requestAnimationFrame(frame);
      return tsIdx;
    },
    async loadI3S(url, options = {}) {
      if (destroyed) throw Error('viewer destroyed');
      const generation = epoch;
      const base = url.replace(/\/+$/, '').replace(/\?f=json$/, '');
      const fetchJson = async (u) => {
        const sep = u.includes('?') ? '&' : '?';
        const res = await boundedFetch(`${u}${sep}f=json`, controller.signal, 16 * 1024 * 1024);
        return JSON.parse(new TextDecoder().decode(res));
      };
      let layerUrl = base;
      let layer = await fetchJson(layerUrl);
      let bslExtent = null;
      if (!layer.nodePages && Array.isArray(layer.layers) && layer.layers.length > 0) {
        const l0 = layer.layers[0];
        if (l0.layerType === 'Building' && l0.fullExtent) bslExtent = l0.fullExtent;
        layerUrl = `${base}/layers/${l0.id ?? 0}`;
        layer = l0.nodePages ? l0 : await fetchJson(layerUrl);
      }
      if (!layer.nodePages && !layer.store?.rootNode && Array.isArray(layer.sublayers) && layer.sublayers.length > 0) {
        const pickSub = (subs) => {
          for (const s of subs) {
            if (s.visibility !== false && (s.layerType === '3DObject' || s.layerType === 'IntegratedMesh')) return s;
          }
          for (const s of subs) {
            if (s.visibility !== false && Array.isArray(s.sublayers)) {
              const inner = pickSub(s.sublayers);
              if (inner) return inner;
            }
          }
          for (const s of subs) {
            if (s.layerType === '3DObject' || s.layerType === 'IntegratedMesh') return s;
            if (Array.isArray(s.sublayers)) {
              const inner = pickSub(s.sublayers);
              if (inner) return inner;
            }
          }
          return subs[0];
        };
        const sub = pickSub(layer.sublayers);
        layerUrl = `${layerUrl.replace(/\/+$/, '')}/sublayers/${sub.id}`;
        layer = await fetchJson(`${layerUrl}/`);
      }
      if (destroyed || generation !== epoch) return;
      let selected = [];
      if (layer.nodePages) {
        const np0 = await fetchJson(`${layerUrl}/nodepages/0`);
        const nodes = (np0.nodes || []).filter((n) => n?.mesh?.geometry?.resource != null && n?.obb?.center);
        nodes.sort((a, b) => (a.level ?? 0) - (b.level ?? 0));
        selected = nodes.slice(0, Number(options.maxNodes ?? 24));
      } else if (layer.store?.rootNode) {
        const rootNode = await fetchJson(`${layerUrl}/nodes/root/`);
        const childRefs = (rootNode.children || []).slice(0, Number(options.maxNodes ?? 32));
        const fetched = await Promise.all(childRefs.map(async (c) => {
          try {
            const nid = c.id ?? c.href?.replace(/^\.\.\//, '');
            if (!nid) return null;
            const nd = await fetchJson(`${layerUrl}/nodes/${nid}/`);
            if (!nd?.obb?.center || !nd?.geometryData?.[0]?.href) return null;
            return {
              obb: nd.obb,
              mesh: { geometry: { resource: nid } },
            };
          } catch { return null; }
        }));
        selected = fetched.filter(Boolean);
      }
      const schemaAttrs = layer.store?.defaultGeometrySchema?.vertexAttributes;
      const bufDef = layer.geometryDefinitions?.[0]?.geometryBuffers?.[0] || {
        offset: 8,
        position: { type: 'Float32', component: 3 },
        normal: schemaAttrs?.normal ? { type: 'Float32', component: 3 } : null,
        uv0: schemaAttrs?.uv0 ? { type: 'Float32', component: 2 } : null,
        color: schemaAttrs?.color ? { type: 'UInt8', component: 4 } : null,
      };
      const enuMatrix = (lonDeg, latDeg, h) => {
        const lon = (lonDeg * Math.PI) / 180, lat = (latDeg * Math.PI) / 180;
        const a = 6378137.0, e2 = 0.00669437999014;
        const sinLat = Math.sin(lat), cosLat = Math.cos(lat), sinLon = Math.sin(lon), cosLon = Math.cos(lon);
        const N = a / Math.sqrt(1 - e2 * sinLat * sinLat);
        const px = (N + h) * cosLat * cosLon, py = (N + h) * cosLat * sinLon, pz = (N * (1 - e2) + h) * sinLat;
        const ex = -sinLon, ey = cosLon, ez = 0;
        const nx = -sinLat * cosLon, ny = -sinLat * sinLon, nz = cosLat;
        const ux = cosLat * cosLon, uy = cosLat * sinLon, uz = sinLat;
        return [ex, ey, ez, 0, nx, ny, nz, 0, ux, uy, uz, 0, px, py, pz, 1];
      };
      const isDegVertex = !layer.nodePages && /4326/.test(layer.store?.vertexCRS || '');
      const degToMeters = (latDeg) => {
        const lat = (latDeg * Math.PI) / 180;
        const a = 6378137.0, e2 = 0.00669437999014;
        const sinLat = Math.sin(lat), cosLat = Math.cos(lat);
        const denom = 1 - e2 * sinLat * sinLat;
        const N = a / Math.sqrt(denom);
        const M = (a * (1 - e2)) / Math.pow(denom, 1.5);
        return [(Math.PI / 180) * N * cosLat, (Math.PI / 180) * M];
      };
      const makeGlb = (rawBuf, obbCenter) => {
        const dv = new DataView(rawBuf.buffer, rawBuf.byteOffset, rawBuf.byteLength);
        const vc = dv.getUint32(0, true);
        if (!vc || vc > 200000) return null;
        let off = bufDef.offset ?? 8;
        const posLen = vc * 12;
        if (off + posLen > rawBuf.byteLength) return null;
        const pf = new Float32Array(rawBuf.buffer, rawBuf.byteOffset + off, vc * 3);
        const posArr = new Float32Array(vc * 3);
        const [mPerLon, mPerLat] = (isDegVertex && obbCenter) ? degToMeters(obbCenter[1]) : [1, 1];
        const min = [Infinity, Infinity, Infinity], max = [-Infinity, -Infinity, -Infinity];
        for (let i = 0; i < vc; i++) {
          // I3S local ENU is Z-up; convert to glTF Y-up (x, z, -y) so gltf_y_up_to_z_up restores Z-up.
          const x = pf[i * 3] * mPerLon, y = pf[i * 3 + 2], z = -(pf[i * 3 + 1] * mPerLat);
          posArr[i * 3] = x; posArr[i * 3 + 1] = y; posArr[i * 3 + 2] = z;
          if (x < min[0]) min[0] = x; if (y < min[1]) min[1] = y; if (z < min[2]) min[2] = z;
          if (x > max[0]) max[0] = x; if (y > max[1]) max[1] = y; if (z > max[2]) max[2] = z;
        }
        const posBytes = new Uint8Array(posArr.buffer);
        off += posLen;
        let normBytes = null;
        if (bufDef.normal && off + vc * 12 <= rawBuf.byteLength) {
          const nf = new Float32Array(rawBuf.buffer, rawBuf.byteOffset + off, vc * 3);
          const normArr = new Float32Array(vc * 3);
          for (let i = 0; i < vc; i++) {
            normArr[i * 3] = nf[i * 3]; normArr[i * 3 + 1] = nf[i * 3 + 2]; normArr[i * 3 + 2] = -nf[i * 3 + 1];
          }
          normBytes = new Uint8Array(normArr.buffer);
          off += vc * 12;
        }
        if (bufDef.uv0 && off + vc * 8 <= rawBuf.byteLength) off += vc * 8;
        let colBytes = null;
        if (bufDef.color && off + vc * 4 <= rawBuf.byteLength) {
          colBytes = rawBuf.subarray(off, off + vc * 4);
          off += vc * 4;
        }
        const totalBin = posBytes.byteLength + (normBytes ? normBytes.byteLength : 0) + (colBytes ? colBytes.byteLength : 0);
        const padBin = (totalBin + 3) & ~3;
        const bin = new Uint8Array(padBin);
        let bOff = 0;
        bin.set(posBytes, bOff); const posOff = bOff; bOff += posBytes.byteLength;
        let normOff = 0;
        if (normBytes) { bin.set(normBytes, bOff); normOff = bOff; bOff += normBytes.byteLength; }
        let colOff = 0;
        if (colBytes) { bin.set(colBytes, bOff); colOff = bOff; bOff += colBytes.byteLength; }
        const bufferViews = [{ buffer: 0, byteOffset: posOff, byteLength: posBytes.byteLength, target: 34962 }];
        const accessors = [{ bufferView: 0, componentType: 5126, count: vc, type: 'VEC3', min, max }];
        const attrs = { POSITION: 0 };
        if (normBytes) {
          attrs.NORMAL = accessors.length;
          bufferViews.push({ buffer: 0, byteOffset: normOff, byteLength: normBytes.byteLength, target: 34962 });
          accessors.push({ bufferView: bufferViews.length - 1, componentType: 5126, count: vc, type: 'VEC3' });
        }
        if (colBytes) {
          attrs.COLOR_0 = accessors.length;
          bufferViews.push({ buffer: 0, byteOffset: colOff, byteLength: colBytes.byteLength, target: 34962 });
          accessors.push({ bufferView: bufferViews.length - 1, componentType: 5121, normalized: true, count: vc, type: 'VEC4' });
        }
        const gltf = {
          asset: { version: '2.0' },
          scene: 0,
          scenes: [{ nodes: [0] }],
          nodes: [{ mesh: 0 }],
          meshes: [{ primitives: [{ attributes: attrs, material: 0, mode: 4 }] }],
          materials: [{ pbrMetallicRoughness: { baseColorFactor: [0.9, 0.9, 0.9, 1.0], metallicFactor: 0.05, roughnessFactor: 0.8 }, doubleSided: true }],
          buffers: [{ byteLength: padBin }],
          bufferViews,
          accessors,
        };
        const jsonRaw = new TextEncoder().encode(JSON.stringify(gltf));
        const jsonPad = (jsonRaw.byteLength + 3) & ~3;
        const glb = new Uint8Array(12 + 8 + jsonPad + 8 + padBin);
        const gdv = new DataView(glb.buffer);
        gdv.setUint32(0, 0x46546C67, true); gdv.setUint32(4, 2, true); gdv.setUint32(8, glb.byteLength, true);
        gdv.setUint32(12, jsonPad, true); gdv.setUint32(16, 0x4E4F534A, true);
        glb.set(jsonRaw, 20); glb.fill(0x20, 20 + jsonRaw.byteLength, 20 + jsonPad);
        const binHdr = 20 + jsonPad;
        gdv.setUint32(binHdr, padBin, true); gdv.setUint32(binHdr + 4, 0x004E4942, true);
        glb.set(bin, binHdr + 8);
        return URL.createObjectURL(new Blob([glb], { type: 'model/gltf-binary' }));
      };
      const children = [];
      let minX = Infinity, minY = Infinity, minZ = Infinity, maxX = -Infinity, maxY = -Infinity, maxZ = -Infinity;
      await Promise.all(selected.map(async (n) => {
        try {
          const res = n.mesh.geometry.resource;
          const raw = await boundedFetch(`${layerUrl}/nodes/${res}/geometries/0`, controller.signal, 16 * 1024 * 1024);
          const glbUrl = makeGlb(raw, n.obb.center);
          if (!glbUrl) return;
          const [lon, lat, h] = n.obb.center;
          const m = enuMatrix(lon, lat, h);
          const cx = m[12], cy = m[13], cz = m[14];
          const r = Math.max(...(n.obb.halfSize || [200, 200, 200]));
          if (cx - r < minX) minX = cx - r; if (cy - r < minY) minY = cy - r; if (cz - r < minZ) minZ = cz - r;
          if (cx + r > maxX) maxX = cx + r; if (cy + r > maxY) maxY = cy + r; if (cz + r > maxZ) maxZ = cz + r;
          children.push({
            boundingVolume: { box: [0, 0, 0, r, 0, 0, 0, r, 0, 0, 0, r] },
            geometricError: 0,
            transform: m,
            content: { uri: glbUrl },
          });
        } catch {}
      }));
      if (destroyed || generation !== epoch || children.length === 0) return;
      console.log('I3S_LOADED:', children.length, 'nodes from', layerUrl);
      const cx = (minX + maxX) * 0.5, cy = (minY + maxY) * 0.5, cz = (minZ + maxZ) * 0.5;
      const hx = Math.max(10, (maxX - minX) * 0.5), hy = Math.max(10, (maxY - minY) * 0.5), hz = Math.max(10, (maxZ - minZ) * 0.5);
      const tilesetJson = {
        asset: { version: '1.0' },
        geometricError: 4096,
        root: {
          boundingVolume: { box: [cx, cy, cz, hx, 0, 0, 0, hy, 0, 0, 0, hz] },
          geometricError: 1024,
          refine: 'ADD',
          children,
        },
      };
      const bytes = new TextEncoder().encode(JSON.stringify(tilesetJson));
      invalidate();
      tilesetHeaders = {};
      tilesetHeadersMap = {};
      viewer.loadTileset(bytes, `${location.origin}${location.pathname}`);
      if (bslExtent && bslExtent.xmin != null && bslExtent.xmax != null && bslExtent.ymin != null && bslExtent.ymax != null) {
        const lon = (bslExtent.xmin + bslExtent.xmax) * 0.5;
        const lat = (bslExtent.ymin + bslExtent.ymax) * 0.5;
        const h = 300.0 + Number(bslExtent.zmax || 0);
        viewer.cameraCommand(JSON.stringify({ type: 'setView', view: { destinationDegrees: [lon, lat, h], heading: 0.0, pitch: -Math.PI * 0.5, roll: 0.0 } }));
      }
      applyTerrain();
      if (!raf) raf = requestAnimationFrame(frame);
    },
    focusEntity(id,range=100000) {return viewer.focusEntity(id,range);},
    async load(url) {
      invalidate(); const generation=epoch; const absolute=new URL(url,location.href).href;
      const bytes=await boundedFetch(absolute,controller.signal); if (destroyed || epoch!==generation) return;
      const magic=String.fromCharCode(...bytes.subarray(0,4));
      if (magic==='glTF' || magic==='b3dm' || magic==='pnts') {invalidate();viewer.loadBytes(bytes);}
      else {const json=JSON.parse(new TextDecoder().decode(bytes));if(Array.isArray(json)) {const revision=entityRevision;const data=await hydrateImages(json,absolute,imageFetch,entityController.signal);if(destroyed||generation!==epoch||revision!==entityRevision)return;viewer.loadCzml(new TextEncoder().encode(JSON.stringify(data)));} else if(json.type) {viewer.addGeoJson(bytes,'{}');} else {invalidate();viewer.loadTileset(bytes,absolute);applyTerrain();}}
      if (!raf) raf=requestAnimationFrame(frame);
    },
    loadBytes(bytes) { invalidate(); if (bytes.byteLength>MAX_BYTES) throw new Error('Input byte limit'); viewer.loadBytes(bytes); },
    loadTilesetJson(json, baseUrl = location.href) {
      if (destroyed) throw new Error('viewer destroyed');
      invalidate();
      const absolute = new URL(baseUrl, location.href).href;
      viewer.loadTileset(new TextEncoder().encode(JSON.stringify(json)), absolute);
      applyTerrain();
      if (!raf) raf = requestAnimationFrame(frame);
    },
    async loadGeoJson(url, style = {}) {
      if(destroyed)throw new Error('viewer destroyed');
      if(geoActive>=4)throw new Error('GeoJSON load concurrency limit');
      const generation=epoch, signal=controller.signal;geoActive++;
      try {
        const bytes=await boundedFetch(new URL(url,location.href).href,signal,8*1024*1024);
        if(destroyed || generation!==epoch)return null;
        let parsed=null;
        try{parsed=JSON.parse(new TextDecoder().decode(bytes));}catch{}
        if(parsed?.type==='FeatureCollection'&&Array.isArray(parsed.features)){
          const pinFeatures=parsed.features.filter(f=>f?.geometry?.type==='Point'&&Array.isArray(f.geometry.coordinates)&&f.properties&&(f.properties['marker-color']||f.properties['marker-symbol']||f.properties['marker-size']));
          if(pinFeatures.length>0){
            const pinCache=new Map();
            const makePin=async(color,symbol,size)=>{
              const key=`${color}|${symbol}|${size}`;
              if(pinCache.has(key))return pinCache.get(key);
              const s=size==='small'?28:size==='large'?42:34, h=Math.round(s*1.44);
              const oc=new OffscreenCanvas(s,h), ctx=oc.getContext('2d');
              const pad=2, bw=s-pad*2, bh=bw, r=6;
              ctx.beginPath();
              ctx.moveTo(pad+r,pad);ctx.lineTo(pad+bw-r,pad);ctx.quadraticCurveTo(pad+bw,pad,pad+bw,pad+r);
              ctx.lineTo(pad+bw,pad+bh-r);ctx.quadraticCurveTo(pad+bw,pad+bh,pad+bw-r,pad+bh);
              ctx.lineTo(s/2+5,pad+bh);ctx.lineTo(s/2,h-2);ctx.lineTo(s/2-5,pad+bh);
              ctx.lineTo(pad+r,pad+bh);ctx.quadraticCurveTo(pad,pad+bh,pad,pad+bh-r);
              ctx.lineTo(pad,pad+r);ctx.quadraticCurveTo(pad,pad,pad+r,pad);ctx.closePath();
              ctx.fillStyle=color||'#7e7e7e';ctx.fill();
              ctx.lineWidth=1.0;ctx.strokeStyle='rgba(255,255,255,0.85)';ctx.stroke();
              if(symbol){
                let drewMaki=false;
                const symStr=String(symbol);
                if(symStr.length>1){
                  try{
                    const makiRes=await fetch(`/assets/maki/${encodeURIComponent(symStr)}.png`);
                    if(makiRes.ok){
                      const bmp=await createImageBitmap(await makiRes.blob());
                      const iconPad=4;
                      ctx.save();
                      ctx.filter='brightness(0) invert(1)';
                      ctx.drawImage(bmp,pad+iconPad,pad+iconPad,bw-iconPad*2,bh-iconPad*2);
                      ctx.restore();
                      bmp.close();
                      drewMaki=true;
                    }
                  }catch{}
                }
                if(!drewMaki){
                  const label=symStr.slice(0,2).toUpperCase();
                  ctx.fillStyle='#ffffff';ctx.font=`bold ${Math.round(bw*0.52)}px sans-serif`;
                  ctx.textAlign='center';ctx.textBaseline='middle';ctx.fillText(label,s/2,pad+bh/2+1);
                }
              }
              const buf=new Uint8Array(await(await oc.convertToBlob({type:'image/png'})).arrayBuffer());
              let bin='';for(let i=0;i<buf.length;i+=8192)bin+=String.fromCharCode(...buf.subarray(i,i+8192));
              const uri=`data:image/png;base64,${btoa(bin)}`;
              pinCache.set(key,uri);return uri;
            };
            const pinEntities=await Promise.all(pinFeatures.map(async(f,i)=>({
              id:`geojson-pin-${i}`,
              positionDegrees:[f.geometry.coordinates[0],f.geometry.coordinates[1],f.geometry.coordinates[2]||5000],
              shape:{type:'billboard',image:await makePin(f.properties['marker-color'],f.properties['marker-symbol'],f.properties['marker-size'])},
              color:[1,1,1,1],fill:true,outline:false,outlineColor:[0,0,0,1],
            })));
            if(destroyed||generation!==epoch)return null;
            await importEntities(pinEntities,location.href,true);
            const rest=parsed.features.filter(f=>!pinFeatures.includes(f));
            if(rest.length===0)return 0;
            return viewer.addGeoJson(new TextEncoder().encode(JSON.stringify({...parsed,features:rest})),JSON.stringify(style));
          }
        }
        return viewer.addGeoJson(bytes,JSON.stringify(style));
      } catch(error) {if(destroyed || generation!==epoch || error?.name==='AbortError')return null;throw error;}
      finally {geoActive--;}
    },
    addGeoJson(value, style = {}) {
      if(destroyed)throw new Error('viewer destroyed');
      const bytes=value instanceof Uint8Array ? value : new TextEncoder().encode(JSON.stringify(value));
      if(bytes.byteLength>8*1024*1024)throw new Error('GeoJSON input byte limit');
      return viewer.addGeoJson(bytes,JSON.stringify(style));
    },
    removeGeoJson(id) {return !destroyed && viewer.removeGeoJson(id);},
    clearGeoJson() {if(!destroyed){invalidate();viewer.clearGeoJson();}},
    focusGeoJson(id) {if(!destroyed)return viewer.focusGeoJson(id);return false;},
    focusGeoJson(id) {return !destroyed && viewer.focusGeoJson(id);},
    loadWorldImagery,
    loadIonImagery,
    loadTerrain,
    loadWorldTerrain,
    showTerrain(){if(destroyed)return;invalidateTerrain();const previous=terrainConfig;terrainConfig={kind:'public'};try{applyTerrain();}catch(error){terrainConfig=previous;throw error;}},
    setTerrariumTerrain(template,maxLevel=15){if(destroyed)return;invalidateTerrain();viewer.setTerrariumTerrain(template,maxLevel);viewer.setTerrainOptions(terrainOptions.exaggeration,terrainOptions.sse);terrainConfig={kind:'terrarium',template,maxLevel};credits();},
    clearTerrain(){if(destroyed)return;invalidateTerrain();terrainConfig=null;viewer.clearTerrain();credits();},
    setTerrainOptions(exaggeration=1,sse=8){if(!destroyed){viewer.setTerrainOptions(exaggeration,sse);terrainOptions={exaggeration,sse};}},
    sampleHeight(longitude,latitude){return destroyed?null:viewer.sampleHeight(longitude,latitude)??null;},
    lookAtTerrain(longitude,latitude,range=20000){if(!destroyed)viewer.lookAtTerrain(longitude,latitude,range);},
    focusLocation(longitude,latitude,height=20000){if(!destroyed)viewer.focusLocation(longitude,latitude,height);},

    showGlobe() { invalidate();viewer.showGlobe();setNaturalEarth();applyTerrain();if(!raf)raf=requestAnimationFrame(frame); },
    setPostProcess(config) { if(!destroyed) viewer.setPostProcess(config ? JSON.stringify(config) : null); },
    setGlobeRender(config) { if(!destroyed) viewer.setGlobeRender(config ? JSON.stringify(config) : null); },
    setClippingPlanes(config) { if(!destroyed) viewer.setClippingPlanes(config ? JSON.stringify(config) : null); },
    setVoxels(spec) { if(!destroyed && typeof viewer.setVoxels==='function') viewer.setVoxels(spec ? JSON.stringify(spec) : null); },
    setClouds(specs) { if(!destroyed && typeof viewer.setClouds==='function') viewer.setClouds(specs ? JSON.stringify(specs) : null); },
    async setPanorama(spec) {
      if (destroyed || typeof viewer.setPanorama !== 'function') return;
      if (!spec || !spec.image) { viewer.setPanorama(null, null); return; }
      const generation = epoch, signal = controller.signal;
      const bytes = await boundedFetch(new URL(spec.image, location.href).href, signal, 32 * 1024 * 1024);
      if (destroyed || generation !== epoch) return;
      viewer.setPanorama(JSON.stringify(spec), bytes);
    },
    setParticleSystems(specs) { if(!destroyed) viewer.setParticleSystems(specs ? JSON.stringify(specs) : null); },
    setSceneMode(mode) { if(!destroyed) viewer.setSceneMode(mode); },
    setOrthographic(opt) { if(!destroyed) viewer.setOrthographic(typeof opt === 'number' ? opt : (opt ? -1 : 0)); },
    setCustomShader(glsl) { if(!destroyed) viewer.setCustomShader(glsl || null); },
    setPointCloudOptions(options) { if(!destroyed) viewer.setPointCloudOptions(typeof options === 'string' ? options : JSON.stringify(options)); },
    setTilesetStyle(style) { if(!destroyed) viewer.setTilesetStyle(typeof style === 'string' ? style : JSON.stringify(style)); },
    setView2D(lon, lat, height, heading = 0) { if(!destroyed) viewer.setView2D(lon, lat, height, heading); },
    zoom(delta) { if(!destroyed)viewer.zoom(delta); },
    resetView() { if(!destroyed)viewer.focusGlobe(); },
    get terrainCredits(){return destroyed?'':viewer.terrainCredits;},
    get imageryCredits() {return destroyed ? '' : viewer.imageryCredits;},
    resize,
    destroy() { if (destroyed) return; destroyed=true;preRenderCallbacks.clear();invalidate();cancelAnimationFrame(raf);for(const cleanup of cleanups) cleanup();viewer.destroy();viewer.free();viewer=null; },
    get diagnostics() {return {epoch,tileRequested,tileCompleted,tileFailed,tilePending:active,imageryPending:imageryActive,errors:tileErrors.map(e=>({...e})),terrainPending:terrainActive,terrainCompleted,terrainFailed,destroyed};},
    get frameStats() {if(destroyed)return null;try{return JSON.parse(viewer.frameStats);}catch{return null;}},
    get stats() { return destroyed ? 'destroyed' : viewer.stats; },
  };
}
