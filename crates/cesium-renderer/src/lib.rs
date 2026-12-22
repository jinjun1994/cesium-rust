//! wgpu 30 renderer: core PBR, sorted alpha, paged dynamic uniforms,
//! robust device state recovery, and multi-tier frame performance telemetry.

pub mod alpha_pipeline_stage;
pub mod egui_overlay;
pub mod appearance;
pub mod atmosphere_pipeline_stage;
pub mod automatic_uniforms;
pub mod axis;
pub mod b3dm_loader;
pub mod batch_table_hierarchy;
pub mod batch_texture_pipeline_stage;
pub mod bounding_volume_semantics;
pub mod builtin_functions;
pub mod buffer;
pub mod buffer_loader;
pub mod camera;
pub mod camera_event_aggregator;
pub mod camera_flight_path;
pub mod buffer_primitive_material;
pub mod capabilities;
pub mod cesium_3d_tile;
pub use cesium_3d_tile::{Cesium3DTile, Cesium3DTileBoundingVolume, Cesium3DTileRefine, MockTileset};
pub mod cesium_3d_tile_content_type;
pub mod cesium_3d_tile_feature;
pub mod cesium_3d_tile_feature_table;
pub mod cesium_3d_tile_style;
pub mod cesium_3d_tile_vector_feature;
pub mod cesium_3d_tileset_heatmap;
pub mod cesium_3d_tileset_metadata;
pub mod cesium_3d_tileset_traversal;
pub use cesium_3d_tileset_traversal::{
    Cesium3DTilesetBaseTraversal, Cesium3DTilesetMostDetailedTraversal, Cesium3DTilesetSkipTraversal,
    Cesium3DTilesetTraversal, TraversalFrameState, TraversalTileNode, TraversalTilesetContext,
};
pub mod cesium_3d_tileset;
pub use cesium_3d_tileset::{
    Cesium3DTileset, Cesium3DTilesetOptions, TilesetAsset, TilesetHeightReference,
};
pub mod cesium_3d_tile_pass_state;
pub mod clipping_plane;
pub mod clipping_plane_collection;
pub mod clipping_polygon;
pub mod clipping_polygon_collection;
pub mod create_vector_tile_buffers;
pub mod classification_model_draw_command;
pub mod model_draw_command;
pub mod model_feature_table;
pub mod model_imagery;
pub mod model_imagery_mapping;
pub mod model_matrix_update_stage;
pub mod model_node;
pub mod node_render_resources;
pub mod node_statistics_pipeline_stage;
pub mod primitive_render_resources;
pub mod primitive_statistics_pipeline_stage;
pub mod primitive_outline_generator;
pub mod primitive_outline_pipeline_stage;
pub mod primitive_load_plan;
pub mod scene_mode_2d_pipeline_stage;
pub mod selected_feature_id_pipeline_stage;
pub mod skinning_pipeline_stage;
pub mod texture_uniform;
pub mod texture_manager;
pub mod tileset_pipeline_stage;
pub mod vertical_exaggeration_pipeline_stage;
pub mod wireframe_pipeline_stage;
pub mod model_primitive_imagery;
pub mod model_reader;
pub mod model_render_resources;
pub mod model_runtime_node;
pub mod model_runtime_primitive;
pub mod model_skin;
pub mod model_scene_graph;
pub mod model_silhouette_pipeline_stage;
pub mod model_splitter_pipeline_stage;
pub mod model_statistics;
pub mod model_type;
pub mod model_utility;
pub mod moon;
pub mod morph_targets_pipeline_stage;
pub mod pick_model;
pub mod picking_pipeline_stage;
pub mod classification_pipeline_stage;
pub mod feature_id_pipeline_stage;
pub mod cloud_collection;
pub mod commands;
pub mod compute_command;
pub mod conditions_expression;
pub mod content_metadata;
pub mod expression;
pub mod cpu_styling_pipeline_stage;
pub mod custom_shader;
pub mod custom_shader_pipeline_stage;
pub mod dequantization_pipeline_stage;
pub mod context;
pub mod credit_display;
pub mod cube_map;
pub mod cube_map_panorama;
pub mod debug_appearance;
pub mod debug_camera_primitive;
pub mod debug_model_matrix_primitive;
pub mod demodernize_shader;
pub mod depth_plane;
pub mod device;
pub mod device_orientation_camera_controller;
pub mod directional_light;
pub mod discard_empty_tile_image_policy;
pub mod discard_missing_tile_image_policy;
pub mod dynamic_atmosphere_lighting_type;
pub mod dynamic_environment_map_manager;
pub mod edge_framebuffer;
pub mod planar_fill_id_framebuffer;
pub mod pnts_parser;
pub mod point_cloud_shading;
pub mod point_cloud_eye_dome_lighting;
pub mod polyline_collection;
pub mod polyline_color_appearance;
pub mod polyline_material_appearance;
pub mod post_process_stage;
pub mod post_process_stage_composite;
pub mod post_process_stage_collection;
pub mod post_process_stage_library;
pub mod primitive_collection;
pub mod primitive_culling;
pub mod primitive_pipeline;
pub mod property_attribute;
pub mod property_attribute_property;
pub mod property_table;
pub mod property_texture;
pub mod property_texture_property;
pub mod quadtree_primitive;
pub mod quadtree_tile;
pub mod quadtree_tile_load_state;
pub mod scene_primitive;
pub mod edge_visibility_pipeline_stage;
pub mod empty_3d_tile_content;
pub mod composite_3d_tile_content;
pub mod cesium_3d_tiles_voxel_provider;
pub use cesium_3d_tiles_voxel_provider::{
    Cesium3DTilesVoxelContent, Cesium3DTilesVoxelProvider, Cesium3DTilesVoxelProviderOptions,
};
pub use composite_3d_tile_content::{
    Composite3DTileContent, CompositeInnerContent, CompositeLeafContent,
};
pub mod equirectangular_panorama;
pub mod ellipsoid_primitive;
pub mod ellipsoid_surface_appearance;
pub mod framebuffer;
pub mod frame_rate_monitor;
pub mod fog;
pub mod frustum_commands;
pub mod multi_frustum;
pub mod multiple_3d_tile_content;
pub mod gltf_buffer_view_loader;
pub mod gltf_draco_loader;
pub mod gltf_gpm_loader;
pub mod gltf_image_loader;
pub mod gltf_index_buffer_loader;
pub mod gltf_json_loader;
pub mod gltf_loader;
pub mod gltf_loader_util;
pub mod gltf_spz_loader;
pub mod gltf_structural_metadata_loader;
pub mod gltf_texture_loader;
pub mod gltf_vertex_buffer_loader;
pub mod geo_json_loader;
pub mod geo_json_primitive;
pub mod gaussian_splat_3d_tile_content;
pub use gaussian_splat_3d_tile_content::{
    GaussianSplat3DTileContent, GaussianSplat3DTileContentOptions, GaussianSplatAttribute,
    GaussianSplatGltfPrimitive,
};
pub mod gaussian_splat_primitive;
pub use gaussian_splat_primitive::{
    GaussianSplatFrameContext, GaussianSplatPrimitive, GaussianSplatPrimitiveOptions,
    GaussianSplatSnapshot, GaussianSplatSortingState, SnapshotState,
};
pub use geo_json_primitive::GeoJsonPrimitive;
pub mod globe;
pub use globe::Globe;
pub mod globe_surface_tile;
pub use globe_surface_tile::{
    GlobeSurfaceTile, MeshCreationOutcome, SurfaceImageryAttachment, SurfaceTerrainData,
    TerrainProviderActions, TerrainRequestOutcome, TerrainState, WaterMaskData, WaterMaskTexture,
};
pub mod globe_surface_tile_provider;
pub use globe_surface_tile_provider::{
    GlobeSurfaceTileProvider, GlobeSurfaceTileProviderOptions, ImageryLayerRecord, SurfaceTileEntry,
};
pub mod globe_translucency_framebuffer;
pub use globe_translucency_framebuffer::GlobeTranslucencyFramebuffer;
pub mod globe_translucency_state;
pub use globe_translucency_state::{
    DerivedCommandType, GlobeTranslucencyConfig, GlobeTranslucencyInput, GlobeTranslucencyState,
};
pub mod geometry_pipeline_stage;
pub mod geometry_3d_tile_content;
pub use geometry_3d_tile_content::{
    generate_geometry_tile_buffer, Geometry3DTileContent, GeometryTileBufferOptions,
};
pub mod google_2d_imagery_provider;
pub mod google_earth_enterprise_imagery_provider;
pub mod google_earth_enterprise_maps_provider;
pub mod google_street_view_cube_map_panorama_provider;
pub mod grid_imagery_provider;
pub mod ground_polyline_primitive;
pub mod ground_primitive;
pub mod classification_primitive;
pub use classification_primitive::{ClassificationPrimitive, ClassificationPrimitiveOptions};
pub mod group_metadata;
pub mod heightmap_tessellator;
pub mod i3dm_loader;
pub mod i3dm_parser;
pub mod i3s_data_provider;
pub mod i3s_decoder;
pub mod i3s_field;
pub mod i3s_layer;
pub mod i3s_node;
pub mod i3s_symbology;
pub mod image_based_lighting;
pub mod image_based_lighting_pipeline_stage;
pub mod imagery_layer;
pub mod imagery_layer_collection;
pub mod imagery_pipeline_stage;
pub mod instancing_pipeline_stage;
pub mod itwin_data;
pub mod ion_imagery_provider;
pub mod job_scheduler;
pub mod json_metadata_table;
pub mod keyframe_node;
pub mod light;
pub mod lighting_pipeline_stage;
pub mod mapbox_imagery_provider;
pub mod mapbox_style_imagery_provider;
pub mod open_street_map_imagery_provider;
pub mod ordered_ground_primitive_collection;
pub mod panorama;
pub mod mapped_positions;
pub mod material_pipeline_stage;
pub mod implicit_subdivision_scheme;
pub mod instance_attribute_semantic;
pub mod implicit_tile_coordinates;
pub mod implicit_availability_bitstream;
pub mod implicit_subtree;
pub mod implicit_tileset;
pub mod implicit_metadata_view;
pub mod implicit_subtree_cache;
pub mod implicit_subtree_metadata;
pub mod implicit_3d_tile_content;
pub mod material;
pub mod material_appearance;
pub mod megatexture;
pub mod metadata_class;
pub mod metadata_class_property;
pub mod metadata_component_type;
pub mod metadata_entity;
pub mod metadata_enum;
pub mod metadata_picking;
pub mod metadata_schema;
pub mod metadata_schema_loader;
pub mod metadata_table;
pub mod metadata_table_property;
pub mod metadata_type;
pub mod metadata_pipeline_stage;
pub mod model;
pub mod model_3d_tile_content;
pub mod model_animation;
pub mod model_animation_channel;
pub mod model_animation_collection;
pub mod model_articulation;
pub mod model_articulation_stage;
pub mod model_clipping_planes_pipeline_stage;
pub mod model_clipping_polygons_pipeline_stage;
pub mod model_color_pipeline_stage;
pub mod metrics;
pub mod model_components;
pub mod pass_state;
pub mod particle;
pub mod particle_emitter;
pub mod particle_system;
pub mod per_instance_color_appearance;
pub mod point_cloud_styling_pipeline_stage;
pub use point_cloud_styling_pipeline_stage::{
    PointCloudAttributeInfo, PointCloudFrameState, PointCloudModelType, PointCloudPrimitiveInfo,
    PointCloudStylingModel, PointCloudStylingPipelineStage, PointCloudStylingRenderResources,
    PointCloudStylingUniformMap, PointCloudTileContentInfo, PointCloudTileRefine,
};
pub mod pick_id;
pub mod picking;
pub mod pipelines;
pub mod pnts_loader;
pub use pnts_loader::{
    PntsAttribute, PntsAttributeType, PntsComponentDatatype, PntsComponents, PntsLoader,
    PntsLoaderOptions, PntsNode, PntsPrimitive, PntsQuantization,
};
pub mod render_state;
pub mod sampler;
pub mod shader_builder;
pub mod shader_cache;
pub mod shader_source;
pub mod shared_context;
pub mod sync;
pub mod texture;
pub mod texture_3d;
pub mod texture_atlas;
pub mod vertex_array;
mod screen_distance;
pub mod uniform;
pub mod uniforms;
pub mod screen_space_camera_controller;
pub mod scene;
pub mod scene_transforms;
pub mod shadow_map;
pub mod shadow_map_shader;
pub mod glsl_to_wgsl;
pub mod shadow_volume_appearance;
pub mod single_tile_imagery_provider;
pub mod sky_atmosphere;
pub mod sky_box;
pub mod snapping;
pub mod spatial_node;
pub mod specular_environment_cube_map;
pub mod structural_metadata;
pub mod style_expression;
pub mod sun_light;
pub mod sun;
pub mod supported_image_formats;
pub mod terrain_fill_mesh;
pub mod terrain;
pub mod tile_bounding_region;
pub mod tile_bounding_s2_cell;
pub mod tile_bounding_sphere;
pub mod tile_bounding_volume;
pub mod tile_coordinates_imagery_provider;
pub mod tile_imagery;
pub mod arc_gis_map_server_imagery_provider;
pub mod azure_2d_imagery_provider;
pub mod batch_table;
pub mod batch_texture;
pub mod bing_maps_imagery_provider;
pub mod tile_map_service_imagery_provider;
pub mod tile_metadata;
pub mod tile_oriented_bounding_box;
pub mod tile_replacement_queue;
pub mod tileset_3d_tile_content;
pub mod tileset_metadata;
pub mod time_dynamic_imagery;
pub mod time_dynamic_point_cloud;
pub mod translucent_tile_classification;
pub mod tween_collection;
pub mod url_template_imagery_provider;
pub mod vector_3d_tile_clamped_polylines;
pub mod vector_3d_tile_content;
pub mod vector_3d_tile_geometry;
pub mod vector_3d_tile_points;
pub mod vector_3d_tile_polygons;
pub mod vector_3d_tile_polylines;
pub mod vertex_attribute_semantic;
pub mod viewport_quad;
pub mod voxel_box_shape;
pub mod voxel_cell;
pub mod voxel_cylinder_shape;
pub mod voxel_ellipsoid_shape;
pub mod voxel_shape_type;
pub mod voxel_primitive;
pub mod voxel_render_resources;
pub mod voxel_traversal;
pub mod web_map_service_imagery_provider;
pub mod web_map_tile_service_imagery_provider;
pub mod build_vector_gltf_from_mvt;
pub mod build_voxel_draw_commands;
pub mod compute_fly_to_location_for_rectangle;
pub mod create_elevation_band_material;
pub mod create_tangent_space_debug_primitive;
pub mod create_world_imagery_async;
pub mod decode_mvt;
pub mod find_content_metadata;
pub mod find_group_metadata;
pub mod find_meshopt_extension;
pub mod find_tile_metadata;
pub mod has_extension;
pub mod parse_batch_table;
pub mod parse_feature_metadata_legacy;
pub mod parse_structural_metadata;
pub mod preprocess_3d_tile_content;
pub mod process_voxel_properties;
pub mod render_buffer_point_collection;
pub mod render_buffer_polygon_collection;
pub mod render_buffer_polyline_collection;
pub mod cesium_widget;
pub mod resource_cache;
pub mod resource_cache_key;
pub mod resource_cache_statistics;
pub mod resource_loader;

use cesium_formats::Primitive as FormatPrimitive;
use cesium_math::{linear_part, relative_model_view, Camera as MathCamera, Cartesian3, Ellipsoid, FixedFrameTransforms};
use glam::{DMat3, DMat4, DVec3, EulerRot};
use std::num::NonZeroU64;
use std::sync::mpsc;
use thiserror::Error;
use wgpu::util::DeviceExt;

pub use alpha_pipeline_stage::{
    AlphaPipelineStage, AlphaRenderResources, ModelAlphaOptions, UniformCallback,
};
pub use appearance::{Appearance, AppearanceOptions};
pub use atmosphere_pipeline_stage::{
    AtmosphereFrameState, AtmosphereModelInfo, AtmospherePipelineStage,
    AtmosphereRenderResources, BoolUniformCallback, ATMOSPHERE_STAGE_FS, ATMOSPHERE_STAGE_VS,
};
pub use automatic_uniforms::{AutomaticUniform, AutomaticUniforms, UniformState};
pub use axis::Axis;
pub use b3dm_loader::{B3dmLoader, B3dmLoaderOptions, B3dmParser, ParsedB3dm};
pub use batch_texture_pipeline_stage::{
    BatchTextureInfo, BatchTexturePipelineStage, BatchTextureRenderResources,
    BatchTextureUniformValue, ModelFeatureTableInfo,
};
pub use batch_table_hierarchy::{
    BatchTableHierarchy, BatchTableHierarchyClass, BatchTableHierarchyError,
};
pub use bounding_volume_semantics::{
    BoundingVolumeSemanticValue, BoundingVolumeSemantics, BoundingVolumeSemanticsResult,
    PropertyBySemantic, TileMetadata,
};
pub use builtin_functions::{BuiltinFunctions, Ray};
pub use buffer::{Buffer, BufferOptions, BufferTarget, BufferUsage, IndexBufferOptions};
pub use buffer_loader::{BufferLoader, BufferLoaderOptions, ResourceLoaderState};
pub use camera::{BoundingSphere, Camera, CameraCanvas, CameraOrientation, CameraViewOptions};
pub use camera_event_aggregator::{CameraEventAggregator, CameraEventType, CameraMovement};
pub use camera_flight_path::{
    CameraFlightOptions, CameraFlightPath, CameraFlightTween, CameraFrustum, FlightCamera,
    FlightScene,
};
pub use buffer_primitive_material::{
    BufferPointMaterial, BufferPointMaterialOptions, BufferPolygonMaterial,
    BufferPolygonMaterialOptions, BufferPolylineMaterial, BufferPolylineMaterialOptions,
    BufferPrimitiveMaterial, BufferPrimitiveMaterialOptions,
};
pub use capabilities::RendererCapabilities;
pub use cesium_3d_tile_content_type::Cesium3DTileContentType;
pub use cesium_3d_tile_feature::{Cesium3DTileFeature, Cesium3DTileFeatureContent};
pub use cesium_3d_tile_feature_table::Cesium3DTileFeatureTable;
pub use cesium_3d_tile_style::{Cesium3DTileStyleDocument, TileStyleExpression};
pub use cesium_3d_tile_vector_feature::Cesium3DTileVectorFeature;
pub use cesium_3d_tileset_heatmap::{
    Cesium3DTilesetHeatmap, HeatmapReferenceValue, HeatmapTile,
};
pub use cesium_3d_tileset_metadata::{Cesium3DTilesetMetadata, Cesium3DTilesetMetadataOptions};
pub use cesium_3d_tile_pass_state::{
    Cesium3DTilePass, Cesium3DTilePassState, Cesium3DTilePassStateOptions,
};
pub use classification_model_draw_command::{
    ClassificationFramePasses, ClassificationFrameState, ClassificationModelDrawCommand,
    ClassificationModelOptions, ClassificationPrimitiveRenderResources,
    ClassificationRuntimePrimitive, StencilConstants,
};
pub use classification_pipeline_stage::{
    ClassificationPipelineStage, ClassificationStageAttribute, ClassificationStageIndices,
    ClassificationStagePrimitive, ClassificationStageRenderResources,
    ClassificationStageRuntimePrimitive, VertexAttributeSemantic,
};
pub use clipping_plane::{ClippingPlane, ClippingPlaneChangeCallback};
pub use clipping_plane_collection::{ClippingPlaneCollection, ClippingPlaneCollectionOptions};
pub use clipping_polygon::{ClippingPolygon, ClippingPolygonOptions};
pub use clipping_polygon_collection::{
    ClippingPolygonCollection, ClippingPolygonCollectionOptions, Intersect,
};
pub use create_vector_tile_buffers::{
    create_vector_tile_buffers_from_model_components, BlendOption, BufferCollection, BufferCollectionGet,
    BufferPoint, BufferPointCollection, BufferPointOptions, BufferPolygon, BufferPolygonCollection,
    BufferPolygonOptions, BufferPolyline, BufferPolylineCollection, BufferPolylineOptions,
    FeatureTableInfo, VectorGltf3DTileContent, VectorGltfFeature, VectorTileResult, VectorTileset,
};
pub use cloud_collection::{
    CloudCollection, CloudCollectionOptions, CloudType, CumulusCloud, CumulusCloudOptions,
};
pub use commands::{
    ClearCommand, ClearCommandOptions, DrawCommand, DrawCommandOptions, FramebufferHandle,
    Pass, RenderStateHandle, ShaderProgramHandle, UniformMapHandle, VertexArrayHandle,
    NUMBER_OF_PASSES,
};
pub use compute_command::{ComputeCommand, ComputeCommandOptions};
pub use conditions_expression::ConditionsExpression;
pub use content_metadata::{ContentMetadata, ContentMetadataOptions};
pub use expression::Expression;
pub use cpu_styling_pipeline_stage::{
    CPUStylingModelOptions, CPUStylingPipelineStage, CPUStylingRenderResources,
    CPUStylingUniformCallback, CPU_STYLING_STAGE_FS, CPU_STYLING_STAGE_VS,
};
pub use custom_shader::{
    CustomShader, CustomShaderMode, CustomShaderOptions, CustomShaderTranslucencyMode,
    CustomShaderUniformCallback, CustomShaderUniformType, CustomShaderValue, FragmentVariableSets,
    LightingModel, TextureUniform, UniformSpecifier, VaryingType, VertexVariableSets,
};
pub use custom_shader_pipeline_stage::{
    CustomShaderAttributeInfo, CustomShaderPipelineStage, CustomShaderPrimitive,
    CustomShaderRenderResources, CUSTOM_SHADER_STAGE_FS, CUSTOM_SHADER_STAGE_VS,
};
pub use dequantization_pipeline_stage::{
    DequantizationAttribute, DequantizationModelOptions, DequantizationPipelineStage,
    DequantizationPrimitive, DequantizationRenderResources, DequantizationUniformCallback,
};
pub use feature_id_pipeline_stage::{
    FeatureIdPipelineStage, FeatureIdRenderResources, FeatureIdVertexAttribute,
    SHADERS_FEATURE_ID_STAGE_FS, SHADERS_FEATURE_ID_STAGE_VS,
};
pub use edge_visibility_pipeline_stage::{
    extract_visible_edges, EdgeDataEntry, EdgeDetectionPipelineStage, EdgeDisplayMode,
    EdgeGeometry, EdgeRenderCommand, EdgeRenderingModel, EdgeVisibilityData,
    EdgeVisibilityLineString, EdgeVisibilityPipelineStage, EdgeVisibilityPrimitive,
    EdgeVisibilityRenderResources, EdgeVisibilityType, VisibleEdgesResult,
    EDGE_DETECTION_STAGE_FS,
};
pub use model_components::Quantization;
pub use context::{Context, ContextLimits, ContextOptions, ReadPixelsOptions};
pub use credit_display::{CreditDisplay, DEFAULT_DELIMITER as DEFAULT_CREDIT_DELIMITER};
pub use cube_map::{load_cube_map, CubeMap, CubeMapFace, CubeMapOptions, CubeMapUrls};
pub use cube_map_panorama::{CubeMapPanorama, CubeMapPanoramaOptions};
pub use debug_appearance::{DebugAppearance, DebugAppearanceOptions};
pub use debug_camera_primitive::{DebugCameraPrimitive, DebugCameraPrimitiveOptions};
pub use debug_model_matrix_primitive::{
    DebugAxis, DebugModelMatrixPrimitive, DebugModelMatrixPrimitiveOptions,
};
pub use demodernize_shader::demodernize_shader;
pub use depth_plane::DepthPlane;
pub use device::{DeviceContext, DeviceStatus};
pub use device_orientation_camera_controller::{
    rotate_camera, CameraOrientationState, DeviceOrientationCameraController,
    DeviceOrientationEvent,
};
pub use directional_light::{DirectionalLight, DirectionalLightError, DirectionalLightOptions};
pub use light::{Light, LightBase};
pub use discard_empty_tile_image_policy::DiscardEmptyTileImagePolicy;
pub use discard_missing_tile_image_policy::{
    DiscardMissingError, DiscardMissingTileImagePolicy, DiscardMissingTileImagePolicyOptions,
};
pub use dynamic_atmosphere_lighting_type::DynamicAtmosphereLightingType;
pub use dynamic_environment_map_manager::{
    DynamicEnvironmentMapManager, DynamicEnvironmentMapManagerOptions,
};
pub use edge_framebuffer::EdgeFramebuffer;
pub use planar_fill_id_framebuffer::PlanarFillIdFramebuffer;
pub use pnts_parser::PntsParser;
pub use point_cloud_eye_dome_lighting::{
    PointCloudCommand, PointCloudEyeDomeLighting, PointCloudEyeDomeLightingFrameState,
};
pub use point_cloud_shading::PointCloudShading;
pub use polyline_collection::{Polyline, PolylineCollection, PolylineOptions};
pub use polyline_color_appearance::{PolylineColorAppearance, PolylineColorAppearanceOptions};
pub use polyline_material_appearance::{
    PolylineMaterialAppearance, PolylineMaterialAppearanceOptions,
};
pub use post_process_stage::{
    PostProcessStage, PostProcessStageOptions, PostProcessStageSampleMode, PostProcessUniformValue,
    SelectedFeature, SelectedIdTextureInfo,
};
pub use post_process_stage_composite::{
    PostProcessStageComposite, PostProcessStageCompositeOptions, PostProcessStageNode,
};
pub use post_process_stage_collection::{PostProcessStageCollection, Tonemapper};
pub use post_process_stage_library::PostProcessStageLibrary;
pub use primitive_collection::{
    MockPrimitive, PrimitiveCollection, PrimitiveCollectionOptions, ScenePrimitive,
};
pub use primitive_culling::PrimitiveCuller;
pub use primitive_pipeline::{CreateGeometryResults, PrimitivePipeline};
pub use property_attribute::PropertyAttribute;
pub use property_attribute_property::PropertyAttributeProperty;
pub use property_table::{PropertyTable, PropertyTableOptions};
pub use property_texture::PropertyTexture;
pub use property_texture_property::PropertyTextureProperty;
pub use structural_metadata::{StructuralMetadata, StructuralMetadataOptions};
pub use style_expression::{StyleExpression, StyleValue, TileFeature};
pub use sun_light::{SunLight, SunLightOptions};
pub use sun::{Sun, SunCommands, SunFramePasses, SunFrameState};
pub use supported_image_formats::{SupportedImageFormats, SupportedImageFormatsOptions};
pub use terrain_fill_mesh::{TerrainFillMesh, TileCoord};
pub use terrain::{Terrain, TerrainEvent};
pub use tile_bounding_region::{
    TileBoundingRegion, TileBoundingRegionCamera, TileBoundingRegionFrameState,
    TileBoundingRegionOptions,
};
pub use tile_bounding_s2_cell::{
    TileBoundingS2Cell, TileBoundingS2CellCamera, TileBoundingS2CellFrameState,
    TileBoundingS2CellOptions,
};
pub use tile_bounding_sphere::{
    TileBoundingSphere, TileBoundingSphereCamera, TileBoundingSphereFrameState,
};
pub use tile_bounding_volume::TileBoundingVolume;
pub use tile_coordinates_imagery_provider::{
    TileCoordinatesImageryProvider, TileCoordinatesImageryProviderOptions,
};
pub use tile_imagery::{ImageryNode, TileImagery};
pub use arc_gis_map_server_imagery_provider::{
    ArcGisBaseMapType, ArcGisMapServerImageryProvider, ArcGisMapServerImageryProviderOptions,
};
pub use azure_2d_imagery_provider::{Azure2DImageryProvider, Azure2DImageryProviderOptions};
pub use batch_table::{BatchTable, BatchTableAttribute, BatchTableTextureData};
pub use batch_texture::{BatchTexture, BatchTextureOptions};
pub use bing_maps_imagery_provider::{
    BingMapsImageryProvider, BingMapsImageryProviderOptions, BingMapsStyle,
};
pub use tile_map_service_imagery_provider::{
    TileMapServiceImageryProvider, TileMapServiceImageryProviderOptions,
};
pub use quadtree_primitive::{
    QuadtreePrimitive, QuadtreePrimitiveOptions, QuadtreeTileProvider, TileReplacementQueue,
};
pub use quadtree_tile::{
    AnyTilingScheme, CustomDataEntry, LRUCache, QuadtreeTile, QuadtreeTileOptions,
    TileSelectionResult,
};
pub use quadtree_tile_load_state::QuadtreeTileLoadState;
pub use scene_primitive::{
    Primitive, PrimitiveAppearance, PrimitiveOptions, PrimitivePasses, PrimitiveRenderFrameState,
};
pub use empty_3d_tile_content::Empty3DTileContent;
pub use equirectangular_panorama::{
    EquirectangularAppearance, EquirectangularMaterial, EquirectangularPanorama,
    EquirectangularPanoramaOptions, EquirectangularPrimitive, EquirectangularUniforms,
    DEFAULT_RADIUS as DEFAULT_EQUIRECTANGULAR_RADIUS,
};
pub use ellipsoid_primitive::{EllipsoidPrimitive, EllipsoidPrimitiveOptions};
pub use ellipsoid_surface_appearance::{
    EllipsoidSurfaceAppearance, EllipsoidSurfaceAppearanceOptions,
};
pub use framebuffer::{
    Framebuffer, FramebufferManager, FramebufferManagerOptions, FramebufferOptions,
    MultisampleFramebuffer, MultisampleFramebufferOptions, PixelDatatype, PixelFormat,
    Renderbuffer, RenderbufferFormat, RenderbufferOptions, MAXIMUM_RENDERBUFFER_SIZE,
};
pub use frame_rate_monitor::{
    FrameRateMonitor, FrameRateMonitorOptions, DEFAULT_MIN_FPS_AFTER_WARMUP, DEFAULT_MIN_FPS_WARMUP,
    DEFAULT_QUIET_PERIOD, DEFAULT_SAMPLING_WINDOW, DEFAULT_WARMUP_PERIOD,
};
pub use fog::{Fog, FogCameraState, FogFrameOutput, FogFrameState};
pub use frustum_commands::FrustumCommands;
pub use multi_frustum::{
    CommandExtent, DebugFrustumStatistics, MultiFrustum, MultiFrustumOptions,
};
pub use multiple_3d_tile_content::{
    Cesium3DContentGroup, InnerContentHeader, InnerTileContent, Multiple3DTileContent,
    TilesetStatistics,
};
pub use time_dynamic_imagery::{
    ReloadFunction, RequestImageFunction, TimeDynamicImagery, TimeDynamicImageryOptions,
};
pub use time_dynamic_point_cloud::{
    PointCloudFrame, TimeDynamicPointCloud, TimeDynamicPointCloudIntervalData,
    TimeDynamicPointCloudOptions,
};
pub use translucent_tile_classification::{
    FrustumCommandsClassification, TranslucentTileClassification,
    TranslucentTileClassificationOptions,
};
pub use tween_collection::{
    Tween, TweenAlphaOptions, TweenCancelCallback, TweenCollection, TweenCompleteCallback,
    TweenMaterial, TweenOffsetOptions, TweenOptions, TweenPropertyOptions, TweenUpdateCallback,
};
pub use url_template_imagery_provider::{
    ImageryProviderError, UrlTemplateImageryProvider, UrlTemplateImageryProviderOptions,
};
pub use vector_3d_tile_clamped_polylines::{
    Vector3DTileClampedPolylines, Vector3DTileClampedPolylinesOptions,
};
pub use vector_3d_tile_content::{
    generate_vector_tile_buffer, Vector3DTileContent, Vector3DTileFeature, VectorTileBufferOptions,
};
pub use vector_3d_tile_geometry::{
    pack_boxes, pack_cylinders, pack_ellipsoids, pack_spheres, Vector3DTileBatch,
    Vector3DTileGeometry, Vector3DTileGeometryOptions, PACKED_BOX_LENGTH, PACKED_CYLINDER_LENGTH,
    PACKED_ELLIPSOID_LENGTH, PACKED_SPHERE_LENGTH,
};
pub use vector_3d_tile_points::{
    decode_positions, encode_positions, un_zig_zag, zig_zag, Cesium3DTilePointFeature,
    Vector3DTilePoints, Vector3DTilePointsOptions,
};
pub use vector_3d_tile_polygons::{
    encode_polygon_positions, Vector3DTilePolygons, Vector3DTilePolygonsOptions,
};
pub use vector_3d_tile_polylines::{Vector3DTilePolylines, Vector3DTilePolylinesOptions};
pub use viewport_quad::ViewportQuad;
pub use voxel_box_shape::{VoxelBoxShape, VoxelShape};
pub use voxel_cell::VoxelCell;
pub use voxel_cylinder_shape::VoxelCylinderShape;
pub use voxel_ellipsoid_shape::VoxelEllipsoidShape;
pub use voxel_shape_type::VoxelShapeType;
pub use voxel_primitive::{
    MockVoxelProvider, VoxelPrimitive, VoxelPrimitiveOptions, VoxelProvider, VoxelStatistics,
};
pub use voxel_render_resources::VoxelRenderResources;
pub use voxel_traversal::VoxelTraversal;
pub use web_map_service_imagery_provider::{
    WebMapServiceImageryProvider, WebMapServiceImageryProviderOptions,
};
pub use web_map_tile_service_imagery_provider::{
    WebMapTileServiceImageryProvider, WebMapTileServiceImageryProviderOptions,
};
pub use build_vector_gltf_from_mvt::{
    build_vector_gltf_from_mvt, DecodedVectorTile, TileCoordinates, VectorTileFeature,
    VectorTileLayer, VectorTilePoint,
};
pub use build_voxel_draw_commands::build_voxel_draw_commands;
pub use compute_fly_to_location_for_rectangle::{
    compute_fly_to_location_for_rectangle, sample_cartographics_for_rectangle,
};
pub use create_elevation_band_material::{
    create_elevation_band_material, ElevationBandEntry, ElevationBandLayer,
    ElevationBandMaterialResult, ELEVATION_BAND_EMPTY_COLOR, ELEVATION_BAND_MAXIMUM_HEIGHT,
    ELEVATION_BAND_MINIMUM_HEIGHT,
};
pub use create_tangent_space_debug_primitive::{
    create_tangent_space_debug_primitive, CreateTangentSpaceDebugPrimitiveOptions,
};
pub use create_world_imagery_async::{
    create_world_imagery_async, create_world_imagery_async_with_fetcher,
    CreateWorldImageryOptions, IonWorldImageryStyle,
};
pub use ion_imagery_provider::{
    ExternalImageryType, IonImageryProvider, IonImageryProviderOptions,
};
pub use decode_mvt::{decode_mvt, DecodedMvt, MvtFeature, MvtLayer, MvtPoint};
pub use find_content_metadata::{
    find_content_metadata, has_find_content_metadata_warned, reset_find_content_metadata_warning,
    TilesetMetadataQuery,
};
pub use find_group_metadata::{
    find_group_metadata, TilesetGroupMetadataQuery, TilesetMetadataExtension,
};
pub use group_metadata::{GroupMetadata, GroupMetadataOptions};
pub use find_meshopt_extension::find_meshopt_extension;
pub use find_tile_metadata::{
    find_tile_metadata, has_find_tile_metadata_warned, reset_find_tile_metadata_warning,
};
pub use has_extension::has_extension;
pub use parse_batch_table::{parse_batch_table, ParseBatchTableOptions};
pub use parse_feature_metadata_legacy::{
    parse_feature_metadata_legacy, ParseFeatureMetadataLegacyOptions,
};
pub use parse_structural_metadata::{
    parse_structural_metadata, ParseStructuralMetadataOptions,
};
pub use preprocess_3d_tile_content::{preprocess_3d_tile_content, PreprocessedContent};
pub use process_voxel_properties::process_voxel_properties;
pub use render_buffer_point_collection::{
    drill_pick_buffer_point_collection, pick_buffer_point_collection,
    render_buffer_point_collection,
};
pub use render_buffer_polygon_collection::{
    drill_pick_buffer_polygon_collection, pick_buffer_polygon_collection,
    render_buffer_polygon_collection,
};
pub use render_buffer_polyline_collection::{
    drill_pick_buffer_polyline_collection, pick_buffer_polyline_collection,
    render_buffer_polyline_collection,
};
pub use keyframe_node::{KeyframeLoadState, KeyframeNode};
pub use open_street_map_imagery_provider::{
    OpenStreetMapImageryProvider, OpenStreetMapImageryProviderOptions,
};
pub use ordered_ground_primitive_collection::{
    next_ground_primitive_id, GroundPrimitive, MockGroundPrimitive,
    OrderedGroundPrimitiveCollection, PrimitiveSubcollection,
};
pub use panorama::{Panorama, PanoramaTrait};
pub use gltf_buffer_view_loader::{
    GltfBufferViewLoader, GltfBufferViewLoaderOptions, MeshoptInfo,
};
pub use geo_json_loader::{GeoJsonLoader, GeoJsonLoaderOptions};
pub use geometry_pipeline_stage::{
    get_attribute_info, AttributeInfo, GeometryFrameState, GeometryModelOptions,
    GeometryPipelineStage, GeometryRenderResources, GeometryRuntimeNode, GeometryRuntimePrimitive,
    GeometryStageVertexAttribute,
};
pub use gltf_gpm_loader::{
    create_covariance_matrix_from_upper_triangle, AnchorPointDirect, AnchorPointIndirect,
    CorrelationGroup, GltfGpmLoader, GltfGpmLocal, GltfMeshPrimitiveGpmLoader,
    GltfMeshPrimitiveGpmLoaderOptions, GpmStorageType, MeshPrimitiveGpmLocal, PpeMetadata,
    PpeTexture, Spdcf,
};
pub use gltf_json_loader::{
    is_supported_extension as is_supported_gltf_extension, GltfJsonLoader, GltfJsonLoaderOptions,
    GLB_CHUNK_TYPE_BIN, GLB_CHUNK_TYPE_JSON, GLB_MAGIC,
};
pub use i3dm_loader::{I3dmLoader, I3dmLoaderOptions};
pub use image_based_lighting_pipeline_stage::{
    IblContext, IblEnvironmentMapManager, IblModelOptions, IblRenderResources, IblUniformCallback,
    ImageBasedLightingPipelineStage, SpecularEnvironmentCubeMap,
};
pub use imagery_layer::*;
pub use imagery_layer_collection::*;
pub use imagery_pipeline_stage::{
    Imagery, ImageryCoverage, ImageryFlags, ImageryFrameState, ImageryInput,
    ImageryModelOptions, ImageryPipelineStage, ImageryRenderResources, ImageryRuntimePrimitive,
    ImageryStageVertexAttribute, ImageryState, ImageryUniforms,
    DEFAULT_BRIGHTNESS as IMAGERY_DEFAULT_BRIGHTNESS,
    DEFAULT_CONTRAST as IMAGERY_DEFAULT_CONTRAST, DEFAULT_GAMMA as IMAGERY_DEFAULT_GAMMA,
    DEFAULT_HUE as IMAGERY_DEFAULT_HUE, DEFAULT_SATURATION as IMAGERY_DEFAULT_SATURATION,
};
pub use instancing_pipeline_stage::{
    InstancingFrameState, InstancingModel, InstancingPipelineStage, InstancingRenderResources,
    InstancingRuntimeNode, InstancingSceneGraph, InstancingVertexAttribute,
    SHADERS_INSTANCING_STAGE_COMMON, SHADERS_INSTANCING_STAGE_VS,
    SHADERS_LEGACY_INSTANCING_STAGE_VS,
};
pub use lighting_pipeline_stage::{
    LightingModelOptions, LightingPipelineStage, LightingRenderResources, ModelLightingOptions,
    SHADERS_LIGHTING_STAGE_FS,
};
pub use mapped_positions::MappedPositions;
pub use material_pipeline_stage::{
    MaterialFrameState, MaterialFrameStateCamera, MaterialFrameStateContext, MaterialFrustum,
    MaterialModelOptions, MaterialPipelineStage, MaterialRenderResources, MaterialUniformCallback,
    MaterialUniformValue, SHADERS_CONSTANT_LOD_STAGE_FS,
    SHADERS_CONSTANT_LOD_STAGE_VS, SHADERS_MATERIAL_STAGE_FS,
};
pub use material::{Fabric, Material, MaterialOptions};
pub use material_appearance::{MaterialAppearance, MaterialAppearanceOptions, MaterialSupport};
pub use moon::{Moon, MoonOptions};
pub use megatexture::Megatexture;
pub use metadata_class::MetadataClass;
pub use metadata_class_property::MetadataClassProperty;
pub use metadata_component_type::MetadataComponentType;
pub use metadata_entity::{MetadataEntity, MetadataEntityBase, MetadataEntityTrait};
pub use metadata_enum::{MetadataEnum, MetadataEnumJson, MetadataEnumValue};
pub use metadata_picking::{
    MetadataPicking, MetadataValue, PickingMetadataProperty, RawMetadataNumber,
};
pub use metadata_schema::MetadataSchema;
pub use metadata_schema_loader::{MetadataSchemaLoader, MetadataSchemaLoaderOptions};
pub use metadata_table::{MetadataTable, MetadataTableOptions};
pub use metadata_table_property::{MetadataTableProperty, MetadataTablePropertyOptions};
pub use metadata_type::{MetadataMathType, MetadataType};
pub use metadata_pipeline_stage::{
    MetadataClassField, MetadataFrameContext, MetadataFrameState, MetadataModel,
    MetadataPipelineStage, MetadataRenderResources, MetadataStatistics, MetadataStatisticsField,
    PointCloudStyle, PropertyStatistics,
    FUNCTION_ID_INITIALIZE_METADATA_FS, FUNCTION_ID_INITIALIZE_METADATA_VS,
    FUNCTION_ID_SET_METADATA_VARYINGS, FUNCTION_SIGNATURE_INITIALIZE_METADATA,
    FUNCTION_SIGNATURE_SET_METADATA_VARYINGS, METADATA_CLASS_FIELDS, METADATA_STATISTICS_FIELDS,
    SHADERS_METADATA_STAGE_FS, SHADERS_METADATA_STAGE_VS, STRUCT_ID_METADATA_CLASS_FS,
    STRUCT_ID_METADATA_CLASS_VS, STRUCT_ID_METADATA_FS, STRUCT_ID_METADATA_STATISTICS_FS,
    STRUCT_ID_METADATA_STATISTICS_VS, STRUCT_ID_METADATA_VS, STRUCT_NAME_METADATA,
    STRUCT_NAME_METADATA_CLASS, STRUCT_NAME_METADATA_STATISTICS,
};
pub use model_3d_tile_content::{
    Cesium3DTileStyle, Model3D, Model3DTileContent, Model3DTileContext, Model3DTilesetContext,
    ModelStatistics,
};
pub use model_animation::*;
pub use model_animation_channel::*;
pub use model_animation_collection::*;
pub use model_articulation::*;
pub use model_articulation_stage::*;
pub use model_clipping_planes_pipeline_stage::*;
pub use model_clipping_polygons_pipeline_stage::*;
pub use model_color_pipeline_stage::*;
pub use model_draw_command::*;
pub use model_feature_table::*;
pub use model_imagery::*;
pub use model_imagery_mapping::*;
pub use model_type::*;
pub use model_matrix_update_stage::*;
pub use model_node::*;
pub use model_runtime_node::*;
pub use model_runtime_primitive::*;
pub use model_skin::*;
pub use model_scene_graph::*;
pub use model_silhouette_pipeline_stage::*;
pub use model_splitter_pipeline_stage::*;
pub use model_statistics::*;
pub use model_utility::*;
pub use morph_targets_pipeline_stage::*;
pub use model::{Model, ModelGltfOptions};
pub use pick_model::{pick_model, PickFrameState};
pub use picking_pipeline_stage::*;
pub use model_primitive_imagery::*;
pub use model_reader::*;
pub use model_render_resources::*;
pub use node_render_resources::*;
pub use node_statistics_pipeline_stage::*;
pub use primitive_render_resources::*;
pub use primitive_statistics_pipeline_stage::*;
pub use primitive_outline_generator::*;
pub use particle::{Particle, ParticleOptions};
pub use particle_emitter::{
    BoxEmitter, CircleEmitter, ConeEmitter, ParticleEmitter, SphereEmitter,
};
pub use particle_system::{
    ParticleBurst, ParticleForceCallback, ParticleSystem, ParticleSystemOptions,
};
pub use per_instance_color_appearance::{
    PerInstanceColorAppearance, PerInstanceColorAppearanceOptions,
};
pub use sync::{Sync, SyncStatus};
pub use shared_context::{SceneContext, SharedContext, SharedContextOptions};
pub use uniform::{Uniform, UniformGetter, UniformMap, UniformType, UniformValue};
pub use texture::{CachedTextureEntry, Texture, TextureCache, TextureOptions};
pub use texture_3d::{Texture3D, Texture3DOptions};
pub use texture_atlas::{TextureAtlas, TextureAtlasOptions};
pub use vertex_array::{
    VertexArray, VertexArrayFacade, VertexArrayFacadeAttribute,
    VertexArrayFacadeItem, VertexArrayFromGeometryOptions, VertexArrayOptions, VertexAttribute,
    VertexAttributeOptions,
};
pub use metrics::{FrameStats, FrameStatsHistory, FrameStatsSummary, StageTimer};
pub use pass_state::PassState;
pub use pick_id::PickId;
pub use picking::{
    FeatureRef, PickVoxelCell, PickedObject, PickingManager, PickingPrimitive,
    ProjectionType as PickProjectionType, RayPickResult, SceneMode as PickSceneMode,
};
pub use render_state::{
    freeze_render_state, BlendEquation, BlendFunction, BlendingState, ColorMaskState, CullFace,
    CullState, DepthFunction, DepthRangeState, DepthTestState, PolygonOffsetState, RenderState,
    SampleCoverageState, ScissorTestState, StencilFunction, StencilOperation, StencilOperationState,
    StencilTestState,
};
pub use sampler::{
    Sampler, SamplerOptions, TextureMagnificationFilter, TextureMinificationFilter, TextureWrap,
};
pub use shader_builder::{
    BuiltShaderProgram, ShaderBuilder, ShaderDestination, ShaderFunction, ShaderStruct,
};
pub use shader_cache::{
    CachedShaderEntry, ShaderCache, ShaderProgram, ShaderProgramOptions, ShaderSourceInput,
    VertexAttributeDesc,
};
pub use shader_source::{ShaderContextInfo, ShaderSource, ShaderSourceOptions};
use picking::{PendingPick, PickRange};
use pipelines::{PipelineCache, PipelineKey, QuantizedVertex};
pub use screen_distance::ScreenDistance;
pub use uniforms::{
    GlobalUniform, MaterialUniform, ObjectUniform, PagedObjectUniforms, DEFAULT_PAGE_CAPACITY,
};
pub use screen_space_camera_controller::ScreenSpaceCameraController;
pub use scene::{Scene, SceneOptions};
pub use scene_transforms::{SceneTransforms, WorldToWindowCoordinatesOptions};
pub use shadow_map::{ShadowBias, ShadowMap, ShadowMapOptions, ShadowPass};
pub use shadow_map_shader::ShadowMapShader;
pub use shadow_volume_appearance::{ShadowAppearanceSource, ShadowVolumeAppearance};
pub use single_tile_imagery_provider::{
    SingleTileImageryProvider, SingleTileImageryProviderFromUrlOptions,
    SingleTileImageryProviderOptions,
};
pub use sky_atmosphere::{SkyAtmosphere, SkyAtmosphereFramePasses, SkyAtmosphereFrameState};
pub use sky_box::{SkyBox, SkyBoxFaceSource, SkyBoxOptions, SkyBoxSources};
pub use snapping::{SceneSnapResult, SnapHit, Snapping};
pub use resource_cache::{CacheEntry, ResourceCache};
pub use resource_cache_key::{
    IndexBufferCacheKeyOptions, ResourceCacheKey, SchemaCacheKeyOptions,
    TextureCacheKeyOptions, VertexBufferCacheKeyOptions,
};
pub use resource_cache_statistics::ResourceCacheStatistics;
pub use resource_loader::{BaseResourceLoader, ResourceLoader};
pub use cesium_widget::*;

#[derive(Debug, Error)]
#[error("renderer: {0}")]
pub struct RenderError(pub String);

pub fn instance() -> wgpu::Instance {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    #[cfg(target_arch = "wasm32")]
    {
        desc.backends = wgpu::Backends::BROWSER_WEBGPU;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        desc.backends = wgpu::Backends::PRIMARY;
    }
    wgpu::Instance::new(desc)
}

/// Canvas commonly advertises only UNORM; an sRGB view avoids duplicate/manual gamma.
pub fn surface_formats(
    caps: &wgpu::SurfaceCapabilities,
) -> Result<(wgpu::TextureFormat, wgpu::TextureFormat), RenderError> {
    let base = caps
        .formats
        .iter()
        .copied()
        .find(|f| f.is_srgb())
        .or_else(|| {
            caps.formats.iter().copied().find(|f| {
                matches!(
                    f,
                    wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Bgra8Unorm
                )
            })
        })
        .ok_or_else(|| RenderError("no compatible 8-bit color surface".into()))?;
    Ok((base, base.add_srgb_suffix()))
}

pub async fn device(
    instance: &wgpu::Instance,
    surface: Option<&wgpu::Surface<'_>>,
) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue), RenderError> {
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: surface,
            ..Default::default()
        })
        .await
        .map_err(|e| RenderError(format!("adapter: {e}")))?;
    let limits = wgpu::Limits::default();
    if !limits.check_limits(&adapter.limits()) {
        return Err(RenderError("adapter below baseline WebGPU limits".into()));
    }
    let mut required_features = wgpu::Features::empty();
    let has_bc = adapter.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC);
    let has_etc2 = adapter.features().contains(wgpu::Features::TEXTURE_COMPRESSION_ETC2);
    let has_astc = adapter.features().contains(wgpu::Features::TEXTURE_COMPRESSION_ASTC);
    if has_bc {
        required_features |= wgpu::Features::TEXTURE_COMPRESSION_BC;
    }
    if has_etc2 {
        required_features |= wgpu::Features::TEXTURE_COMPRESSION_ETC2;
    }
    if has_astc {
        required_features |= wgpu::Features::TEXTURE_COMPRESSION_ASTC;
    }
    cesium_math::set_ktx2_supported_formats(cesium_math::KTX2SupportedFormats {
        bc7: has_bc,
        s3tc: has_bc,
        astc: has_astc,
        etc: has_etc2,
        etc1: has_etc2,
        pvrtc: false,
    });
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("cesium-rs baseline"),
            required_features,
            required_limits: limits,
            ..Default::default()
        })
        .await
        .map_err(|e| RenderError(format!("device: {e}")))?;
    Ok((adapter, device, queue))
}

/// Color data is encoded as sRGB RGBA8. Dimensions and byte count are validated.
pub struct BaseColorTexture<'a> {
    pub width: u32,
    pub height: u32,
    pub rgba: &'a [u8],
}

#[inline]
fn rgb8_to_565(r: u8, g: u8, b: u8) -> u16 {
    (((r as u16) >> 3) << 11) | (((g as u16) >> 2) << 5) | ((b as u16) >> 3)
}

fn encode_bc1_block(rgba: &[u8], w: usize, bx: usize, by: usize) -> [u8; 8] {
    let mut min_rgb = [255u8; 3];
    let mut max_rgb = [0u8; 3];
    let mut lum_min = u32::MAX;
    let mut lum_max = 0u32;
    let mut px = [[0u8; 3]; 16];
    for dy in 0..4 {
        let row = (by * 4 + dy) * w + bx * 4;
        for dx in 0..4 {
            let off = (row + dx) * 4;
            let (r, g, b) = (rgba[off], rgba[off + 1], rgba[off + 2]);
            px[dy * 4 + dx] = [r, g, b];
            let lum = r as u32 * 77 + g as u32 * 150 + b as u32 * 29;
            if lum < lum_min {
                lum_min = lum;
                min_rgb = [r, g, b];
            }
            if lum > lum_max {
                lum_max = lum;
                max_rgb = [r, g, b];
            }
        }
    }
    let mut c0 = rgb8_to_565(max_rgb[0], max_rgb[1], max_rgb[2]);
    let mut c1 = rgb8_to_565(min_rgb[0], min_rgb[1], min_rgb[2]);
    if c0 < c1 {
        std::mem::swap(&mut c0, &mut c1);
        std::mem::swap(&mut max_rgb, &mut min_rgb);
    }
    let mut out = [0u8; 8];
    out[0..2].copy_from_slice(&c0.to_le_bytes());
    out[2..4].copy_from_slice(&c1.to_le_bytes());
    if c0 == c1 {
        return out;
    }
    let dr = max_rgb[0] as i32 - min_rgb[0] as i32;
    let dg = max_rgb[1] as i32 - min_rgb[1] as i32;
    let db = max_rgb[2] as i32 - min_rgb[2] as i32;
    let denom = (dr * dr + dg * dg + db * db).max(1);
    let mut indices = 0u32;
    for (i, p) in px.iter().enumerate() {
        let t = ((p[0] as i32 - min_rgb[0] as i32) * dr
            + (p[1] as i32 - min_rgb[1] as i32) * dg
            + (p[2] as i32 - min_rgb[2] as i32) * db) as f32
            / denom as f32;
        let code = if t >= 0.833 {
            0u32
        } else if t >= 0.5 {
            2u32
        } else if t >= 0.167 {
            3u32
        } else {
            1u32
        };
        indices |= code << (i * 2);
    }
    out[4..8].copy_from_slice(&indices.to_le_bytes());
    out
}

fn encode_bc3_block(rgba: &[u8], w: usize, bx: usize, by: usize) -> [u8; 16] {
    let mut a_min = 255u8;
    let mut a_max = 0u8;
    let mut alphas = [255u8; 16];
    for dy in 0..4 {
        let row = (by * 4 + dy) * w + bx * 4;
        for dx in 0..4 {
            let a = rgba[(row + dx) * 4 + 3];
            alphas[dy * 4 + dx] = a;
            a_min = a_min.min(a);
            a_max = a_max.max(a);
        }
    }
    let mut out = [0u8; 16];
    out[0] = a_max;
    out[1] = a_min;
    if a_max > a_min {
        let span = (a_max - a_min) as f32;
        let mut bits = 0u64;
        for (i, &a) in alphas.iter().enumerate() {
            let q = (((a_max - a) as f32 / span) * 7.0).round().clamp(0.0, 7.0) as u8;
            let code = match q {
                0 => 0u64,
                7 => 1u64,
                v => (v + 1) as u64,
            };
            bits |= code << (i * 3);
        }
        let b = bits.to_le_bytes();
        out[2..8].copy_from_slice(&b[0..6]);
    }
    let bc1 = encode_bc1_block(rgba, w, bx, by);
    out[8..16].copy_from_slice(&bc1);
    out
}

fn compress_bc_rgba(rgba: &[u8], w: u32, h: u32, bc3: bool) -> Vec<u8> {
    let bw = (w as usize) / 4;
    let bh = (h as usize) / 4;
    let block_bytes = if bc3 { 16 } else { 8 };
    let mut out = Vec::with_capacity(bw * bh * block_bytes);
    for by in 0..bh {
        for bx in 0..bw {
            if bc3 {
                out.extend_from_slice(&encode_bc3_block(rgba, w as usize, bx, by));
            } else {
                out.extend_from_slice(&encode_bc1_block(rgba, w as usize, bx, by));
            }
        }
    }
    out
}

fn color_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    data: &BaseColorTexture<'_>,
) -> Result<(wgpu::TextureView, usize), RenderError> {
    let bytes = (data.width as usize)
        .checked_mul(data.height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| RenderError("texture size overflow".into()))?;
    if data.width == 0
        || data.height == 0
        || data.width > device.limits().max_texture_dimension_2d
        || data.height > device.limits().max_texture_dimension_2d
        || data.rgba.len() != bytes
    {
        return Err(RenderError("invalid texture dimensions/bytes".into()));
    }
    let can_bc = device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC)
        && data.width >= 16
        && data.height >= 16
        && data.width % 4 == 0
        && data.height % 4 == 0;
    if can_bc {
        let has_alpha = data.rgba.chunks_exact(4).any(|p| p[3] < 255);
        let format = if has_alpha {
            wgpu::TextureFormat::Bc3RgbaUnormSrgb
        } else {
            wgpu::TextureFormat::Bc1RgbaUnormSrgb
        };
        let encoded = compress_bc_rgba(data.rgba, data.width, data.height, has_alpha);
        let block_bytes = if has_alpha { 16 } else { 8 };
        let texture = attachment(
            device,
            data.width,
            data.height,
            format,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        );
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &encoded,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some((data.width / 4) * block_bytes),
                rows_per_image: Some(data.height / 4),
            },
            wgpu::Extent3d {
                width: data.width,
                height: data.height,
                depth_or_array_layers: 1,
            },
        );
        return Ok((texture.create_view(&Default::default()), encoded.len()));
    }
    let texture = attachment(
        device,
        data.width,
        data.height,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
    );
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        data.rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(data.width * 4),
            rows_per_image: Some(data.height),
        },
        wgpu::Extent3d {
            width: data.width,
            height: data.height,
            depth_or_array_layers: 1,
        },
    );
    Ok((texture.create_view(&Default::default()), bytes))
}

fn material_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let mut entries = vec![wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: NonZeroU64::new(128),
        },
        count: None,
    }];
    for slot in 0..5 {
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 1 + slot * 2,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        });
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 2 + slot * 2,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        });
    }
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("PBR material layout"),
        entries: &entries,
    })
}

fn texture_sampler(device: &wgpu::Device, s: cesium_formats::TextureSampler) -> wgpu::Sampler {
    let wrap = |v| match v {
        33071 => wgpu::AddressMode::ClampToEdge,
        33648 => wgpu::AddressMode::MirrorRepeat,
        _ => wgpu::AddressMode::Repeat,
    };
    let nearest = matches!(s.min, 9728 | 9984 | 9986);
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("glTF sampler"),
        address_mode_u: wrap(s.wrap_s),
        address_mode_v: wrap(s.wrap_t),
        mag_filter: if s.mag == 9728 {
            wgpu::FilterMode::Nearest
        } else {
            wgpu::FilterMode::Linear
        },
        min_filter: if nearest {
            wgpu::FilterMode::Nearest
        } else {
            wgpu::FilterMode::Linear
        },
        mipmap_filter: if matches!(s.min, 9986 | 9987) {
            wgpu::MipmapFilterMode::Linear
        } else {
            wgpu::MipmapFilterMode::Nearest
        },
        lod_max_clamp: if s.min == 9728 || s.min == 9729 {
            0.0
        } else {
            32.0
        },
        ..Default::default()
    })
}

/// Complete box-filtered mip chain; color maps filter in linear light, scalar maps stay linear.
fn pbr_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    image: &cesium_formats::TextureImage,
    srgb: bool,
) -> Result<(wgpu::TextureView, usize), RenderError> {
    let (mut w, mut h) = (image.width, image.height);
    if let Some((cfmt, cbytes)) = &image.compressed {
        use cesium_formats::CompressedTextureFormat as C;
        let feats = device.features();
        let wgpu_fmt = match cfmt {
            C::Bc1Rgba if feats.contains(wgpu::Features::TEXTURE_COMPRESSION_BC) => Some(if srgb { wgpu::TextureFormat::Bc1RgbaUnormSrgb } else { wgpu::TextureFormat::Bc1RgbaUnorm }),
            C::Bc2Rgba if feats.contains(wgpu::Features::TEXTURE_COMPRESSION_BC) => Some(if srgb { wgpu::TextureFormat::Bc2RgbaUnormSrgb } else { wgpu::TextureFormat::Bc2RgbaUnorm }),
            C::Bc3Rgba if feats.contains(wgpu::Features::TEXTURE_COMPRESSION_BC) => Some(if srgb { wgpu::TextureFormat::Bc3RgbaUnormSrgb } else { wgpu::TextureFormat::Bc3RgbaUnorm }),
            C::Bc7Rgba if feats.contains(wgpu::Features::TEXTURE_COMPRESSION_BC) => Some(if srgb { wgpu::TextureFormat::Bc7RgbaUnormSrgb } else { wgpu::TextureFormat::Bc7RgbaUnorm }),
            C::Etc2Rgb8 if feats.contains(wgpu::Features::TEXTURE_COMPRESSION_ETC2) => Some(if srgb { wgpu::TextureFormat::Etc2Rgb8UnormSrgb } else { wgpu::TextureFormat::Etc2Rgb8Unorm }),
            C::Etc2Rgba8 if feats.contains(wgpu::Features::TEXTURE_COMPRESSION_ETC2) => Some(if srgb { wgpu::TextureFormat::Etc2Rgba8UnormSrgb } else { wgpu::TextureFormat::Etc2Rgba8Unorm }),
            C::Astc4x4 if feats.contains(wgpu::Features::TEXTURE_COMPRESSION_ASTC) => Some(wgpu::TextureFormat::Astc {
                block: wgpu::AstcBlock::B4x4,
                channel: if srgb { wgpu::AstcChannel::UnormSrgb } else { wgpu::AstcChannel::Unorm },
            }),
            _ => None,
        };
        if let Some(format) = wgpu_fmt {
            let (bw, bh) = cfmt.block_size();
            let bbytes = cfmt.block_bytes();
            let blocks_w = w.div_ceil(bw).max(1);
            let blocks_h = h.div_ceil(bh).max(1);
            let expected = (blocks_w * blocks_h * bbytes) as usize;
            if w > 0 && h > 0 && cbytes.len() >= expected {
                let aligned_w = blocks_w * bw;
                let aligned_h = blocks_h * bh;
                let tex = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("compressed KTX2 texture"),
                    size: wgpu::Extent3d { width: aligned_w, height: aligned_h, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                });
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &tex,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    &cbytes[..expected],
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(blocks_w * bbytes),
                        rows_per_image: Some(blocks_h),
                    },
                    wgpu::Extent3d { width: aligned_w, height: aligned_h, depth_or_array_layers: 1 },
                );
                return Ok((tex.create_view(&Default::default()), expected));
            }
        }
    }
    if w == 0
        || h == 0
        || w > device.limits().max_texture_dimension_2d
        || h > device.limits().max_texture_dimension_2d
        || image.rgba.len() != w as usize * h as usize * 4
    {
        return Err(RenderError("invalid PBR image".into()));
    }
    let can_bc = device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC)
        && w >= 16
        && h >= 16
        && w % 4 == 0
        && h % 4 == 0;
    let has_alpha = can_bc && image.rgba.chunks_exact(4).any(|p| p[3] < 255);
    let max_mips = 32 - w.max(h).leading_zeros();
    let count = if can_bc {
        if w.is_power_of_two() && h.is_power_of_two() {
            (w.min(h).trailing_zeros().saturating_sub(1)).max(1).min(max_mips)
        } else {
            1
        }
    } else {
        max_mips
    };
    let format = if can_bc {
        match (has_alpha, srgb) {
            (false, true) => wgpu::TextureFormat::Bc1RgbaUnormSrgb,
            (false, false) => wgpu::TextureFormat::Bc1RgbaUnorm,
            (true, true) => wgpu::TextureFormat::Bc3RgbaUnormSrgb,
            (true, false) => wgpu::TextureFormat::Bc3RgbaUnorm,
        }
    } else if srgb {
        wgpu::TextureFormat::Rgba8UnormSrgb
    } else {
        wgpu::TextureFormat::Rgba8Unorm
    };
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("glTF texture + mips"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: count,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let mut data = image.rgba.clone();
    let mut gpu_bytes = 0usize;
    for level in 0..count {
        if can_bc {
            let encoded = compress_bc_rgba(&data, w, h, has_alpha);
            let block_bytes = if has_alpha { 16 } else { 8 };
            gpu_bytes += encoded.len();
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &tex,
                    mip_level: level,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &encoded,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some((w / 4) * block_bytes),
                    rows_per_image: Some(h / 4),
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
        } else {
            gpu_bytes += data.len();
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &tex,
                    mip_level: level,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w * 4),
                    rows_per_image: Some(h),
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
        }
        if level + 1 == count {
            break;
        }
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = vec![0; (nw * nh * 4) as usize];
        for y in 0..nh {
            for x in 0..nw {
                for channel in 0..4 {
                    let mut sum = 0.0;
                    let mut n = 0;
                    for sy in y * h / nh..(y + 1) * h / nh {
                        for sx in x * w / nw..(x + 1) * w / nw {
                            let mut v = data[((sy * w + sx) * 4 + channel) as usize] as f32 / 255.0;
                            if srgb && channel < 3 {
                                v = if v <= 0.04045 {
                                    v / 12.92
                                } else {
                                    ((v + 0.055) / 1.055).powf(2.4)
                                };
                            }
                            sum += v;
                            n += 1;
                        }
                    }
                    let mut v = sum / n as f32;
                    if srgb && channel < 3 {
                        v = if v <= 0.0031308 {
                            v * 12.92
                        } else {
                            1.055 * v.powf(1.0 / 2.4) - 0.055
                        };
                    }
                    next[((y * nw + x) * 4 + channel) as usize] = (v * 255.0).round() as u8;
                }
            }
        }
        data = next;
        w = nw;
        h = nh;
    }
    Ok((tex.create_view(&Default::default()), gpu_bytes))
}

#[derive(Clone, Copy)]
enum UploadMode {
    Triangles,
    Screen,
    WideLine,
    Lines,
    Points,
    Globe,
    Imagery,
    ImageryNearest,
    Tileset,
    UnclippedTileset,
    TilesetPoints,
}

/// Point diameter and optional geometric-error attenuation, in framebuffer pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointStyle {
    pub size: f32,
    /// Geometric error already multiplied by its scale, in world units.
    pub geometric_error: Option<f32>,
    pub maximum_attenuation: f32,
    pub normal_shading: bool,
    pub back_face_culling: bool,
}
impl Default for PointStyle {
    fn default() -> Self {
        Self {
            size: 1.0,
            geometric_error: None,
            maximum_attenuation: 16.0,
            normal_shading: true,
            back_face_culling: false,
        }
    }
}
impl PointStyle {
    fn validate(self) -> Result<(), RenderError> {
        if !self.size.is_finite()
            || !(1.0..=4096.0).contains(&self.size)
            || !self.maximum_attenuation.is_finite()
            || !(1.0..=4096.0).contains(&self.maximum_attenuation)
            || self
                .geometric_error
                .is_some_and(|v| !v.is_finite() || v < 0.0)
        {
            return Err(RenderError("invalid point style".into()));
        }
        Ok(())
    }
}

pub struct GpuMesh {
    pub id: u64,
    pub model: DMat4,
    pub bytes: usize,
    pub vertex_bytes: usize,
    pub texture_bytes: usize,
    pub texture_refs: Vec<(u64, std::sync::Arc<wgpu::TextureView>, usize)>,
    pub pickable: bool,
    vertex: wgpu::Buffer,
    index: wgpu::Buffer,
    index_format: wgpu::IndexFormat,
    count: u32,
    material: wgpu::BindGroup,
    variant: u8,
    alpha_blend: bool,
    two_pass: bool,
    line: bool,
    point: bool,
    point_style: PointStyle,
    screen: bool,
    wide_line: bool,
    depth_fail: bool,
    screen_distance: ScreenDistance,
    screen_offset: [f32; 2],
    screen_rotation: f32,
    center: DVec3,
    radius: f32,
    feature_count: u32,
    pub earth: bool,
    pub z_index: i32,
    pub split_direction: i8,
    pub classification: bool,
    pub quantized: bool,
}

impl GpuMesh {
    /// Returns the active style for a point mesh.
    pub fn point_style(&self) -> Option<PointStyle> {
        self.point.then_some(self.point_style)
    }
}

struct PassOptions<'a> {
    pick: bool,
    scissor: Option<(u32, u32)>,
    overlays: &'a [bool],
    camera: Option<&'a MathCamera>,
}

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PostProcessConfig {
    pub bloom: bool,
    pub bloom_intensity: f32,
    pub bloom_threshold: f32,
    pub depth_of_field: bool,
    pub focal_distance: f32,
    pub dof_delta: f32,
    pub ambient_occlusion: bool,
    pub ao_intensity: f32,
    pub ao_only: bool,
    pub fog: bool,
    pub fog_density: f32,
    pub fog_color: [f32; 4],
    pub fog_by_distance: [f32; 4],
    pub black_and_white: bool,
    pub bw_gradations: f32,
    pub brightness: Option<f32>,
    pub edl: bool,
    pub edl_strength: f32,
    pub edl_radius: f32,
    pub mosaic: bool,
    pub mosaic_block_size: f32,
    pub lens_flare: bool,
    pub lens_flare_intensity: f32,
    pub lens_flare_halo_width: f32,
}

impl Default for PostProcessConfig {
    fn default() -> Self {
        Self {
            bloom: false,
            bloom_intensity: 0.35,
            bloom_threshold: 0.75,
            depth_of_field: false,
            focal_distance: 5.0,
            dof_delta: 1.0,
            ambient_occlusion: false,
            ao_intensity: 3.0,
            ao_only: false,
            fog: false,
            fog_density: 0.0002,
            fog_color: [0.7, 0.78, 0.88, 1.0],
            fog_by_distance: [0.0; 4],
            black_and_white: false,
            bw_gradations: 8.0,
            brightness: None,
            edl: false,
            edl_strength: 1.0,
            edl_radius: 1.0,
            mosaic: false,
            mosaic_block_size: 8.0,
            lens_flare: false,
            lens_flare_intensity: 2.0,
            lens_flare_halo_width: 0.4,
        }
    }
}

impl PostProcessConfig {
    pub fn enabled(&self) -> bool {
        self.bloom
            || self.depth_of_field
            || self.ambient_occlusion
            || self.fog
            || self.black_and_white
            || self.brightness.is_some()
            || self.edl
            || self.mosaic
            || self.lens_flare
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct PostUniform {
    flags: [u32; 4],
    bloom_bw: [f32; 4],
    dof_ao: [f32; 4],
    fog_color: [f32; 4],
    edl: [f32; 4],
    fog_by_distance: [f32; 4],
}

fn default_edge_color() -> [f32; 4] {
    [1.0, 1.0, 1.0, 1.0]
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClippingPlanesConfig {
    #[serde(default)]
    pub planes: Vec<[f64; 4]>,
    #[serde(default)]
    pub union: bool,
    #[serde(default)]
    pub union_clipping_regions: Option<bool>,
    #[serde(default)]
    pub edge_width: f32,
    #[serde(default = "default_edge_color")]
    pub edge_color: [f32; 4],
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub model_clipping_only: bool,
    #[serde(default)]
    pub model_matrix_degrees: Option<[f64; 3]>,
    #[serde(default)]
    pub heading_pitch_roll: Option<[f64; 3]>,
    #[serde(default)]
    pub polygon_degrees: Option<Vec<[f64; 2]>>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GlobeRenderConfig {
    pub show: bool,
    pub cartographic_limit_rect: Option<[f32; 4]>,
    pub back_face_culling: bool,
    pub sky_atmosphere_show: bool,
    #[serde(default = "default_vertical_exaggeration_bool")]
    pub show_ground_atmosphere: bool,
    pub color_to_alpha: Option<[f32; 4]>,
    pub globe_base_color: [f32; 4],
    pub translucency_enabled: bool,
    pub front_face_alpha_by_distance: Option<[f32; 4]>,
    pub front_face_alpha: f32,
    pub imagery_adjustment: [f32; 4],
    pub imagery_gamma: f32,
    pub enable_lighting: bool,
    pub elevation_ramp_mode: f32,
    pub contour_spacing: f32,
    #[serde(default)]
    pub shadows: bool,
    #[serde(default)]
    pub light_direction: Option<[f64; 3]>,
    #[serde(default)]
    pub exposure: Option<f32>,
    #[serde(default)]
    pub clipping_planes: Option<ClippingPlanesConfig>,
    #[serde(default = "default_vertical_exaggeration")]
    pub vertical_exaggeration: f32,
    #[serde(default)]
    pub vertical_exaggeration_relative_height: f32,
    #[serde(default = "default_vertical_exaggeration")]
    pub ibl_intensity: f32,
    #[serde(default = "default_vertical_exaggeration_bool")]
    pub depth_test_against_terrain: bool,
    #[serde(default)]
    pub sky_atmosphere_shift: [f32; 4],
}

fn default_vertical_exaggeration() -> f32 {
    1.0
}

fn default_vertical_exaggeration_bool() -> bool {
    true
}

impl Default for GlobeRenderConfig {
    fn default() -> Self {
        Self {
            show: true,
            cartographic_limit_rect: None,
            back_face_culling: true,
            sky_atmosphere_show: true,
            show_ground_atmosphere: true,
            color_to_alpha: None,
            globe_base_color: [0.0, 0.0, 1.0, 1.0],
            translucency_enabled: false,
            front_face_alpha_by_distance: None,
            front_face_alpha: 1.0,
            imagery_adjustment: [1.0, 1.0, 0.0, 1.0],
            imagery_gamma: 1.0,
            enable_lighting: false,
            elevation_ramp_mode: 0.0,
            contour_spacing: 0.0,
            shadows: false,
            light_direction: None,
            exposure: None,
            clipping_planes: None,
            vertical_exaggeration: 1.0,
            vertical_exaggeration_relative_height: 0.0,
            ibl_intensity: 1.0,
            depth_test_against_terrain: true,
            sky_atmosphere_shift: [0.0; 4],
        }
    }
}

pub struct Renderer {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub width: u32,
    pub height: u32,
    pub selected: Option<FeatureRef>,
    pub device_context: DeviceContext,
    pub metrics_history: FrameStatsHistory,
    pub render_dirty: bool,
    format: wgpu::TextureFormat,
    global_layout: wgpu::BindGroupLayout,
    global_buffer: wgpu::Buffer,
    global_group: wgpu::BindGroup,
    shadow_global_group: wgpu::BindGroup,
    drape_texture: wgpu::TextureView,
    drape_sampler: wgpu::Sampler,
    drape_rect: [f32; 4],
    object_layout: wgpu::BindGroupLayout,
    paged_uniforms: PagedObjectUniforms,
    material_layout: wgpu::BindGroupLayout,
    white_texture: wgpu::TextureView,
    texture_cache: std::collections::HashMap<(u64, u32, u32, bool), (std::sync::Weak<wgpu::TextureView>, usize)>,
    color_sampler: wgpu::Sampler,
    tile_sampler: wgpu::Sampler,
    tile_nearest_sampler: wgpu::Sampler,
    pipeline_cache: PipelineCache,
    pipeline_layout: wgpu::PipelineLayout,
    custom_shaders: std::collections::HashMap<u64, (wgpu::RenderPipeline, wgpu::RenderPipeline)>,
    active_custom_shader: Option<u64>,
    sky_pipeline: wgpu::RenderPipeline,
    pub post_process: PostProcessConfig,
    pub globe_render: GlobeRenderConfig,
    pub clock_time: f64,
    pub clipping_planes: Option<ClippingPlanesConfig>,
    pub split_position: f32,
    post_layout: wgpu::BindGroupLayout,
    post_pipeline: wgpu::RenderPipeline,
    post_uniform: wgpu::Buffer,
    post_color: Option<(wgpu::TextureView, u32, u32)>,
    post_group: Option<wgpu::BindGroup>,
    class_back_pipeline: wgpu::RenderPipeline,
    class_front_pipeline: wgpu::RenderPipeline,
    class_back_pipeline_q: wgpu::RenderPipeline,
    class_front_pipeline_q: wgpu::RenderPipeline,
    class_composite_pipeline: wgpu::RenderPipeline,
    class_composite_layout: wgpu::BindGroupLayout,
    earth_depth_pipeline: wgpu::RenderPipeline,
    earth_depth_pipeline_q: wgpu::RenderPipeline,
    class_tex: Option<(wgpu::TextureView, u32, u32)>,
    class_count_tex: Option<wgpu::TextureView>,
    class_group: Option<wgpu::BindGroup>,
    pub egui: egui_overlay::EguiOverlay,
    depth: wgpu::TextureView,
    edl_depth: wgpu::TextureView,
    edl_depth_pipeline: wgpu::RenderPipeline,
    shadow_view: wgpu::TextureView,
    shadow_dummy_view: wgpu::TextureView,
    shadow_sampler: wgpu::Sampler,
    shadow_pipeline: wgpu::RenderPipeline,
    shadow_pipeline_q: wgpu::RenderPipeline,
    last_shadow_key: Option<u64>,
    pick_texture: wgpu::Texture,
    pick_view: wgpu::TextureView,
    pick_depth: wgpu::TextureView,
    pending: Option<PendingPick>,
    next_mesh: u64,
}

fn uniform_layout(device: &wgpu::Device, size: u64, dynamic: bool) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("uniform layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: dynamic,
                min_binding_size: NonZeroU64::new(size),
            },
            count: None,
        }],
    })
}

fn uniform_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    buffer: &wgpu::Buffer,
    size: u64,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("uniform group"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer,
                offset: 0,
                size: NonZeroU64::new(size),
            }),
        }],
    })
}

pub fn attachment(
    device: &wgpu::Device,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("frame attachment"),
        size: wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

fn depth(device: &wgpu::Device, w: u32, h: u32) -> wgpu::TextureView {
    attachment(
        device,
        w,
        h,
        wgpu::TextureFormat::Depth32Float,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    )
    .create_view(&Default::default())
}

/// Computes Earth-to-Sun unit direction in ECEF for UTC Unix seconds `clock_time`.
/// Falls back to `2023-12-25T14:00:00Z` (`1_703_512_800.0`) when unset or near epoch (`abs() < 1e8`).
pub fn compute_sun_direction_ecef(clock_time: f64) -> DVec3 {
    const DEFAULT_REFERENCE_UNIX: f64 = 1_703_512_800.0;
    let unix_seconds = if clock_time.is_finite() && clock_time.abs() >= 1e8 {
        clock_time
    } else {
        DEFAULT_REFERENCE_UNIX
    };
    let date = cesium_math::JulianDate::new(
        2_440_587.5,
        unix_seconds,
        cesium_math::TimeStandard::UTC,
    );
    let icrf_to_fixed =
        cesium_math::CelestialFrameTransforms::compute_icrf_to_central_body_fixed_matrix(&date);
    let sun_icrf =
        cesium_math::Simon1994PlanetaryPositions::compute_sun_position_in_earth_inertial_frame(
            Some(&date),
        );
    let sun_ecef = icrf_to_fixed.multiply_by_vector(sun_icrf);
    DVec3::new(sun_ecef.x, sun_ecef.y, sun_ecef.z)
        .try_normalize()
        .unwrap_or_else(|| DVec3::new(0.79, -0.46, -0.40).normalize())
}

impl Renderer {
    pub fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        let device_context = DeviceContext::new(&device);

        if !format.is_srgb() {
            return Err(RenderError("baseline requires an sRGB color target".into()));
        }

        let global_size = std::mem::size_of::<GlobalUniform>() as u64;
        let gl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("global layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: NonZeroU64::new(global_size),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let ol = uniform_layout(&device, 144, true);
        let ml = material_layout(&device);

        let (white_texture, _) = color_texture(
            &device,
            &queue,
            &BaseColorTexture {
                width: 1,
                height: 1,
                rgba: &[255, 255, 255, 255],
            },
        )?;

        let color_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("equirectangular color sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let tile_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("imagery tile sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let tile_nearest_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("imagery tile nearest sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        let (drape_texture, _) = color_texture(
            &device,
            &queue,
            &BaseColorTexture {
                width: 1,
                height: 1,
                rgba: &[0, 0, 0, 0],
            },
        )?;
        let drape_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("drape imagery sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let shadow_view = depth(&device, 1024, 1024);
        let shadow_dummy_view = depth(&device, 1, 1);
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow comparison sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let global_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("global uniforms"),
            size: global_size,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let global_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("global bind group"),
            layout: &gl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &global_buffer,
                        offset: 0,
                        size: NonZeroU64::new(global_size),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&shadow_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&drape_texture),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(&drape_sampler),
                },
            ],
        });
        let shadow_global_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow global bind group"),
            layout: &gl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &global_buffer,
                        offset: 0,
                        size: NonZeroU64::new(global_size),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&shadow_dummy_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&shadow_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&drape_texture),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(&drape_sampler),
                },
            ],
        });

        // Dynamically paged uniform manager
        let paged_uniforms = PagedObjectUniforms::new(&device, &ol, DEFAULT_PAGE_CAPACITY);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("mesh and ID shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/mesh.wgsl").into()),
        });

        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("baseline groups"),
            bind_group_layouts: &[Some(&gl), Some(&ol), Some(&ml)],
            immediate_size: 0,
        });

        let pipeline_cache = PipelineCache::build(&device, &shader, &layout, format);
        let shadow_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("shadow layout"),
            bind_group_layouts: &[Some(&gl), Some(&ol)],
            immediate_size: 0,
        });
        let shadow_attributes = wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Uint32,
            4 => Float32x2, 5 => Float32x4, 6 => Float32x4
        ];
        let shadow_attributes_q = wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Snorm8x4, 2 => Float16x2, 3 => Uint32,
            4 => Float16x2, 5 => Unorm8x4, 6 => Snorm8x4
        ];
        let make_shadow_pipeline = |stride: u64, attrs: &[wgpu::VertexAttribute]| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("shadow depth pipeline"),
                layout: Some(&shadow_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("shadow_vs"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: stride,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: attrs,
                    })],
                },
                fragment: None,
                primitive: wgpu::PrimitiveState {
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: wgpu::DepthBiasState {
                        constant: 2,
                        slope_scale: 2.0,
                        clamp: 0.0,
                    },
                }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let shadow_pipeline = make_shadow_pipeline(std::mem::size_of::<cesium_formats::Vertex>() as u64, &shadow_attributes);
        let shadow_pipeline_q = make_shadow_pipeline(std::mem::size_of::<QuantizedVertex>() as u64, &shadow_attributes_q);
        let edl_depth_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("edl point depth pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_point"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<cesium_formats::Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &shadow_attributes,
                })],
            },
            fragment: None,
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let sky_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sky shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/sky.wgsl").into()),
        });
        let sky_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("sky layout"),
            bind_group_layouts: &[Some(&gl)],
            immediate_size: 0,
        });
        let sky_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sky pipeline"),
            layout: Some(&sky_layout),
            vertex: wgpu::VertexState {
                module: &sky_shader,
                entry_point: Some("vs_sky"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &sky_shader,
                entry_point: Some("fs_sky"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });

        let post_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("post process layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: NonZeroU64::new(std::mem::size_of::<PostUniform>() as u64),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let post_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("post process shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/post_process.wgsl").into()),
        });
        let post_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("post process pipeline layout"),
            bind_group_layouts: &[Some(&post_layout)],
            immediate_size: 0,
        });
        let post_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("post process pipeline"),
            layout: Some(&post_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &post_shader,
                entry_point: Some("vs_post"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &post_shader,
                entry_point: Some("fs_post"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let post_uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("post process uniform"),
            size: std::mem::size_of::<PostUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let class_attrs = wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Uint32,
            4 => Float32x2, 5 => Float32x4, 6 => Float32x4
        ];
        let class_attrs_q = wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Snorm8x4, 2 => Float16x2, 3 => Uint32,
            4 => Float16x2, 5 => Unorm8x4, 6 => Snorm8x4
        ];
        let make_class_pipeline = |label: &str, cull: wgpu::Face, cmp: wgpu::CompareFunction, op: wgpu::BlendOperation, stride: u64, attrs: &[wgpu::VertexAttribute]| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: stride,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: attrs,
                    })],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_class"),
                    compilation_options: Default::default(),
                    targets: &[
                        Some(wgpu::ColorTargetState {
                            format: wgpu::TextureFormat::Rgba16Float,
                            blend: Some(wgpu::BlendState {
                                color: wgpu::BlendComponent {
                                    src_factor: wgpu::BlendFactor::SrcAlpha,
                                    dst_factor: wgpu::BlendFactor::One,
                                    operation: op,
                                },
                                alpha: wgpu::BlendComponent {
                                    src_factor: wgpu::BlendFactor::One,
                                    dst_factor: wgpu::BlendFactor::One,
                                    operation: op,
                                },
                            }),
                            write_mask: wgpu::ColorWrites::ALL,
                        }),
                        Some(wgpu::ColorTargetState {
                            format: wgpu::TextureFormat::Rgba16Float,
                            blend: Some(wgpu::BlendState {
                                color: wgpu::BlendComponent {
                                    src_factor: wgpu::BlendFactor::One,
                                    dst_factor: wgpu::BlendFactor::One,
                                    operation: op,
                                },
                                alpha: wgpu::BlendComponent {
                                    src_factor: wgpu::BlendFactor::One,
                                    dst_factor: wgpu::BlendFactor::One,
                                    operation: op,
                                },
                            }),
                            write_mask: wgpu::ColorWrites::ALL,
                        }),
                    ],
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: Some(cull),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(cmp),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let v_stride = std::mem::size_of::<cesium_formats::Vertex>() as u64;
        let q_stride = std::mem::size_of::<QuantizedVertex>() as u64;
        let class_back_pipeline = make_class_pipeline(
            "classification back pipeline",
            wgpu::Face::Front,
            wgpu::CompareFunction::LessEqual,
            wgpu::BlendOperation::Add,
            v_stride,
            &class_attrs,
        );
        let class_front_pipeline = make_class_pipeline(
            "classification front pipeline",
            wgpu::Face::Back,
            wgpu::CompareFunction::Less,
            wgpu::BlendOperation::ReverseSubtract,
            v_stride,
            &class_attrs,
        );
        let class_back_pipeline_q = make_class_pipeline(
            "classification back pipeline quantized",
            wgpu::Face::Front,
            wgpu::CompareFunction::LessEqual,
            wgpu::BlendOperation::Add,
            q_stride,
            &class_attrs_q,
        );
        let class_front_pipeline_q = make_class_pipeline(
            "classification front pipeline quantized",
            wgpu::Face::Back,
            wgpu::CompareFunction::Less,
            wgpu::BlendOperation::ReverseSubtract,
            q_stride,
            &class_attrs_q,
        );
        let earth_depth_attrs = wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Uint32,
            4 => Float32x2, 5 => Float32x4, 6 => Float32x4
        ];
        let earth_depth_attrs_q = wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Snorm8x4, 2 => Float16x2, 3 => Uint32,
            4 => Float16x2, 5 => Unorm8x4, 6 => Snorm8x4
        ];
        let make_earth_depth_pipeline = |stride: u64, attrs: &[wgpu::VertexAttribute]| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("earth classification depth pipeline"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: stride,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: attrs,
                    })],
                },
                fragment: None,
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let earth_depth_pipeline = make_earth_depth_pipeline(v_stride, &earth_depth_attrs);
        let earth_depth_pipeline_q = make_earth_depth_pipeline(q_stride, &earth_depth_attrs_q);
        let class_composite_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("classification composite layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Depth,
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 5,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                ],
            });
        let class_composite_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("classification composite pipeline layout"),
                bind_group_layouts: &[Some(&class_composite_layout)],
                immediate_size: 0,
            });
        let class_composite_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("classification composite pipeline"),
            layout: Some(&class_composite_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &post_shader,
                entry_point: Some("vs_post"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &post_shader,
                entry_point: Some("fs_class_composite"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });

        let dep = depth(&device, width, height);
        let edl_dep = depth(&device, width, height);
        let pd = depth(&device, width, height);
        let pt = attachment(
            &device,
            width,
            height,
            wgpu::TextureFormat::R32Uint,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        let pv = pt.create_view(&Default::default());
        let egui = egui_overlay::EguiOverlay::new(&device, format);

        Ok(Self {
            device,
            queue,
            width,
            height,
            selected: None,
            device_context,
            metrics_history: FrameStatsHistory::new(120, false),
            render_dirty: true,
            format,
            global_layout: gl,
            global_buffer,
            global_group,
            shadow_global_group,
            drape_texture,
            drape_sampler,
            drape_rect: [1.0, 1.0, -1.0, -1.0],
            object_layout: ol,
            paged_uniforms,
            material_layout: ml,
            white_texture,
            texture_cache: std::collections::HashMap::new(),
            color_sampler,
            tile_sampler,
            tile_nearest_sampler,
            pipeline_cache,
            pipeline_layout: layout,
            custom_shaders: std::collections::HashMap::new(),
            active_custom_shader: None,
            sky_pipeline,
            post_process: PostProcessConfig::default(),
            globe_render: GlobeRenderConfig::default(),
            clock_time: 0.0,
            clipping_planes: None,
            split_position: 0.5,
            post_layout,
            post_pipeline,
            post_uniform,
            post_color: None,
            post_group: None,
            class_back_pipeline,
            class_front_pipeline,
            class_back_pipeline_q,
            class_front_pipeline_q,
            class_composite_pipeline,
            class_composite_layout,
            earth_depth_pipeline,
            earth_depth_pipeline_q,
            class_tex: None,
            class_count_tex: None,
            class_group: None,
            egui,
            depth: dep,
            edl_depth: edl_dep,
            edl_depth_pipeline,
            shadow_view,
            shadow_dummy_view,
            shadow_sampler,
            shadow_pipeline,
            shadow_pipeline_q,
            last_shadow_key: None,
            pick_texture: pt,
            pick_view: pv,
            pick_depth: pd,
            pending: None,
            next_mesh: 0,
        })
    }

    fn rebuild_global_groups(&mut self) {
        let global_size = std::mem::size_of::<GlobalUniform>() as u64;
        self.global_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("global bind group"),
            layout: &self.global_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &self.global_buffer,
                        offset: 0,
                        size: NonZeroU64::new(global_size),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.shadow_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&self.drape_texture),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(&self.drape_sampler),
                },
            ],
        });
        self.shadow_global_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow global bind group"),
            layout: &self.global_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &self.global_buffer,
                        offset: 0,
                        size: NonZeroU64::new(global_size),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.shadow_dummy_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.shadow_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&self.drape_texture),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(&self.drape_sampler),
                },
            ],
        });
        self.render_dirty = true;
    }

    pub fn set_drape_imagery(
        &mut self,
        rect_rad: [f32; 4],
        rgba: &[u8],
        width: u32,
        height: u32,
    ) -> Result<(), RenderError> {
        self.drape_texture = color_texture(
            &self.device,
            &self.queue,
            &BaseColorTexture {
                width: width.max(1),
                height: height.max(1),
                rgba,
            },
        )?.0;
        self.drape_rect = rect_rad;
        self.rebuild_global_groups();
        Ok(())
    }

    pub fn clear_drape_imagery(&mut self) {
        self.drape_rect = [1.0, 1.0, -1.0, -1.0];
        self.render_dirty = true;
    }

    pub fn set_custom_shader(&mut self, glsl: Option<&str>) -> Result<(), RenderError> {
        let Some(src) = glsl else {
            self.active_custom_shader = None;
            self.render_dirty = true;
            return Ok(());
        };
        let key = glsl_to_wgsl::shader_key(src);
        if !self.custom_shaders.contains_key(&key) {
            let wgsl = glsl_to_wgsl::transpile_fragment_glsl(src).map_err(RenderError)?;
            let module = self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("custom glsl shader"),
                source: wgpu::ShaderSource::Wgsl(wgsl.into()),
            });
            let attrs = wgpu::vertex_attr_array![
                0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Uint32,
                4 => Float32x2, 5 => Float32x4, 6 => Float32x4
            ];
            let attrs_q = wgpu::vertex_attr_array![
                0 => Float32x3, 1 => Snorm8x4, 2 => Float16x2, 3 => Uint32,
                4 => Float16x2, 5 => Unorm8x4, 6 => Snorm8x4
            ];
            let make_custom = |stride: u64, a: &[wgpu::VertexAttribute]| {
                self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("custom glsl pipeline"),
                    layout: Some(&self.pipeline_layout),
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some("vs_main"),
                        compilation_options: Default::default(),
                        buffers: &[Some(wgpu::VertexBufferLayout {
                            array_stride: stride,
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: a,
                        })],
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &module,
                        entry_point: Some("fs_custom"),
                        compilation_options: Default::default(),
                        targets: &[Some(wgpu::ColorTargetState {
                            format: self.format,
                            blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                    }),
                    primitive: wgpu::PrimitiveState {
                        cull_mode: Some(wgpu::Face::Back),
                        ..Default::default()
                    },
                    depth_stencil: Some(wgpu::DepthStencilState {
                        format: wgpu::TextureFormat::Depth32Float,
                        depth_write_enabled: Some(true),
                        depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                    multisample: Default::default(),
                    multiview_mask: None,
                    cache: None,
                })
            };
            let pipeline = make_custom(std::mem::size_of::<cesium_formats::Vertex>() as u64, &attrs);
            let pipeline_q = make_custom(std::mem::size_of::<QuantizedVertex>() as u64, &attrs_q);
            self.custom_shaders.insert(key, (pipeline, pipeline_q));
        }
        self.active_custom_shader = Some(key);
        self.render_dirty = true;
        Ok(())
    }
    pub fn check_health(&mut self) -> Result<(), RenderError> {
        self.device_context
            .poll_health()
            .map_err(|e| RenderError(format!("GPU failure: {e}")))
    }

    pub fn device_status(&self) -> &DeviceStatus {
        &self.device_context.status
    }

    pub fn mark_device_lost(&mut self, reason: &str, message: &str) {
        self.device_context.mark_lost(reason, message);
        self.pending = None;
        self.selected = None;
        self.render_dirty = true;
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// Discard pending picks after layer removal without recreating attachments.
    pub fn invalidate_pick(&mut self) {
        self.device_context.epoch = self.device_context.epoch.wrapping_add(1);
        self.selected = None;
        self.pending = None;
        self.render_dirty = true;
    }

    pub fn request_render(&mut self) {
        self.render_dirty = true;
    }

    pub fn is_render_dirty(&self) -> bool {
        self.render_dirty
    }

    pub fn mark_render_clean(&mut self) {
        self.render_dirty = false;
    }

    pub fn stats_summary(&self) -> Option<FrameStatsSummary> {
        self.metrics_history.summary()
    }

    pub fn resize(&mut self, w: u32, h: u32) -> Result<(), RenderError> {
        self.check_health()?;
        if w > self.device.limits().max_texture_dimension_2d
            || h > self.device.limits().max_texture_dimension_2d
        {
            return Err(RenderError("viewport exceeds adapter limit".into()));
        }
        self.width = w;
        self.height = h;
        self.device_context.epoch = self.device_context.epoch.wrapping_add(1);
        self.render_dirty = true;

        if w == 0 || h == 0 {
            return Ok(());
        }
        self.depth = depth(&self.device, w, h);
        self.edl_depth = depth(&self.device, w, h);
        self.post_color = None;
        self.post_group = None;
        self.class_tex = None;
        self.class_count_tex = None;
        self.class_group = None;
        self.pick_depth = depth(&self.device, w, h);
        self.pick_texture = attachment(
            &self.device,
            w,
            h,
            wgpu::TextureFormat::R32Uint,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        self.pick_view = self.pick_texture.create_view(&Default::default());
        Ok(())
    }

    pub fn upload(
        &mut self,
        p: &FormatPrimitive,
        model: DMat4,
        pickable: bool,
    ) -> Result<GpuMesh, RenderError> {
        match p.material.topology {
            cesium_formats::PrimitiveTopology::Triangles => {
                self.upload_material(p, model, pickable, None, UploadMode::Triangles)
            }
            cesium_formats::PrimitiveTopology::Lines => self.upload_lines(p, model, pickable),
            cesium_formats::PrimitiveTopology::Points => {
                let mut mesh = self.upload_points(p, model, pickable)?;
                let _ = Self::configure_points(
                    &mut mesh,
                    PointStyle {
                        size: p.material.point_size,
                        ..Default::default()
                    },
                );
                Ok(mesh)
            }
        }
    }

    /// Upload a 3D tileset tile primitive, tagged so that clipping planes targeting tilesets apply.
    pub fn upload_unclipped_tileset(
        &mut self,
        p: &FormatPrimitive,
        model: DMat4,
        pickable: bool,
    ) -> Result<GpuMesh, RenderError> {
        match p.material.topology {
            cesium_formats::PrimitiveTopology::Triangles => {
                self.upload_material(p, model, pickable, None, UploadMode::UnclippedTileset)
            }
            _ => self.upload_tileset(p, model, pickable),
        }
    }
    pub fn upload_tileset(
        &mut self,
        p: &FormatPrimitive,
        model: DMat4,
        pickable: bool,
    ) -> Result<GpuMesh, RenderError> {
        match p.material.topology {
            cesium_formats::PrimitiveTopology::Triangles => {
                self.upload_material(p, model, pickable, None, UploadMode::Tileset)
            }
            cesium_formats::PrimitiveTopology::Lines => self.upload_lines(p, model, pickable),
            cesium_formats::PrimitiveTopology::Points => {
                let mut mesh = self.upload_material(p, model, pickable, None, UploadMode::TilesetPoints)?;
                let _ = Self::configure_points(
                    &mut mesh,
                    PointStyle {
                        size: p.material.point_size,
                        ..Default::default()
                    },
                );
                Ok(mesh)
            }
        }
    }

    /// Polyline strips with previous/next ECEF positions and framebuffer-pixel widths.
    pub fn upload_wide_line(
        &mut self,
        p: &FormatPrimitive,
        model: DMat4,
        pickable: bool,
    ) -> Result<GpuMesh, RenderError> {
        self.upload_material(p, model, pickable, None, UploadMode::WideLine)
    }

    /// Camera-facing quads whose local XY coordinates are framebuffer pixels.
    pub fn upload_screen(
        &mut self,
        p: &FormatPrimitive,
        model: DMat4,
        pickable: bool,
    ) -> Result<GpuMesh, RenderError> {
        self.upload_material(p, model, pickable, None, UploadMode::Screen)
    }

    pub fn configure_screen_distance(
        mesh: &mut GpuMesh,
        options: ScreenDistance,
        pixel_offset: [f32; 2],
        rotation: f32,
    ) -> Result<(), RenderError> {
        if !mesh.screen {
            return Err(RenderError(
                "screen distance options require a screen mesh".into(),
            ));
        }
        options.validate()?;
        if !rotation.is_finite() || rotation.abs() > 10000. {
            return Err(RenderError("screen rotation limit".into()));
        }
        mesh.screen_rotation = rotation;
        if pixel_offset
            .iter()
            .any(|v| !v.is_finite() || v.abs() > 4096.)
        {
            return Err(RenderError("screen offset limit".into()));
        }
        mesh.screen_offset = pixel_offset;
        mesh.screen_distance = options;
        Ok(())
    }

    pub fn upload_lines(
        &mut self,
        p: &FormatPrimitive,
        model: DMat4,
        pickable: bool,
    ) -> Result<GpuMesh, RenderError> {
        if !p.indices.len().is_multiple_of(2) {
            return Err(RenderError("line-list indices must form pairs".into()));
        }
        self.upload_material(p, model, pickable, None, UploadMode::Lines)
    }

    /// Upload points once and expand each into a screen-facing instanced quad.
    pub fn upload_points(
        &mut self,
        p: &FormatPrimitive,
        model: DMat4,
        pickable: bool,
    ) -> Result<GpuMesh, RenderError> {
        if p.indices
            .iter()
            .enumerate()
            .all(|(i, &index)| index as usize == i)
            && p.indices.len() == p.vertices.len()
        {
            return self.upload_material(p, model, pickable, None, UploadMode::Points);
        }
        let vertices = p
            .indices
            .iter()
            .map(|&i| {
                p.vertices
                    .get(i as usize)
                    .copied()
                    .ok_or_else(|| RenderError("point index out of range".into()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut expanded = p.clone();
        expanded.vertices = vertices;
        self.upload_material(&expanded, model, pickable, None, UploadMode::Points)
    }

    /// Updates a point mesh without re-uploading its vertex buffer.
    pub fn configure_points(mesh: &mut GpuMesh, style: PointStyle) -> Result<(), RenderError> {
        if !mesh.point {
            return Err(RenderError("point style requires a point mesh".into()));
        }
        style.validate()?;
        mesh.point_style = style;
        Ok(())
    }

    pub fn upload_globe(
        &mut self,
        p: &FormatPrimitive,
        texture: &BaseColorTexture<'_>,
    ) -> Result<GpuMesh, RenderError> {
        self.upload_material(p, DMat4::IDENTITY, false, Some(texture), UploadMode::Globe)
    }

    /// Terrain retains a double-precision RTC transform while sharing the globe material path.
    pub fn upload_terrain(
        &mut self,
        p: &FormatPrimitive,
        texture: &BaseColorTexture<'_>,
    ) -> Result<GpuMesh, RenderError> {
        self.upload_material(p, p.transform, false, Some(texture), UploadMode::Globe)
    }

    pub fn upload_imagery(
        &mut self,
        p: &FormatPrimitive,
        texture: &BaseColorTexture<'_>,
    ) -> Result<GpuMesh, RenderError> {
        self.upload_imagery_filtered(p, texture, false)
    }

    pub fn upload_imagery_filtered(
        &mut self,
        p: &FormatPrimitive,
        texture: &BaseColorTexture<'_>,
        nearest: bool,
    ) -> Result<GpuMesh, RenderError> {
        self.upload_material(
            p,
            DMat4::IDENTITY,
            false,
            Some(texture),
            if nearest {
                UploadMode::ImageryNearest
            } else {
                UploadMode::Imagery
            },
        )
    }

    /// Geometry for a coverage region, sharing the ancestor's texture and material.
    pub fn upload_shared_globe(
        &mut self,
        p: &FormatPrimitive,
        source: &GpuMesh,
    ) -> Result<GpuMesh, RenderError> {
        let mut mesh = self.upload_material(p, DMat4::IDENTITY, false, None, UploadMode::Globe)?;
        mesh.material = source.material.clone();
        mesh.variant = source.variant;
        mesh.alpha_blend = source.alpha_blend;
        mesh.two_pass = source.two_pass;
        Ok(mesh)
    }

    fn upload_material(
        &mut self,
        p: &FormatPrimitive,
        model: DMat4,
        pickable: bool,
        texture: Option<&BaseColorTexture<'_>>,
        mode: UploadMode,
    ) -> Result<GpuMesh, RenderError> {
        let earth = matches!(
            mode,
            UploadMode::Globe | UploadMode::Imagery | UploadMode::ImageryNearest
        );
        let tileset = matches!(mode, UploadMode::Tileset | UploadMode::TilesetPoints);
        let unclipped_tileset = matches!(mode, UploadMode::UnclippedTileset);
        let tile = matches!(mode, UploadMode::Imagery | UploadMode::ImageryNearest);
        let tile_nearest = matches!(mode, UploadMode::ImageryNearest);
        let line = matches!(mode, UploadMode::Lines);
        let point = matches!(mode, UploadMode::Points | UploadMode::TilesetPoints);
        self.check_health()?;
        if p.indices.is_empty() || p.vertices.is_empty() {
            return Err(RenderError("empty primitive".into()));
        }
        if !model.is_finite() || model.determinant().abs() < 1e-20 {
            return Err(RenderError("singular model matrix".into()));
        }
        #[inline]
        fn f32_to_f16(val: f32) -> u16 {
            let bits = val.to_bits();
            let sign = ((bits >> 16) & 0x8000) as u16;
            let exp = ((bits >> 23) & 0xff) as i32;
            let mant = bits & 0x7fffff;
            if exp == 0xff {
                return sign | 0x7c00 | if mant != 0 { 1 } else { 0 };
            }
            let new_exp = exp - 127 + 15;
            if new_exp >= 31 {
                return sign | 0x7c00;
            }
            if new_exp <= 0 {
                if new_exp < -10 {
                    return sign;
                }
                let m = (mant | 0x800000) >> (1 - new_exp + 13);
                return sign | (m as u16);
            }
            sign | ((new_exp as u16) << 10) | ((mant >> 13) as u16)
        }
        #[inline]
        fn q_snorm8(v: f32) -> i8 {
            (v.clamp(-1.0, 1.0) * 127.0).round() as i8
        }
        #[inline]
        fn q_unorm8(v: f32) -> u8 {
            (v.clamp(0.0, 1.0) * 255.0).round() as u8
        }
        let can_quantize = !line
            && !point
            && !matches!(mode, UploadMode::WideLine | UploadMode::Screen)
            && p.vertices.iter().all(|v| {
                v.color.iter().all(|&c| c.is_finite() && (0.0..=1.0).contains(&c))
                    && v.uv[0].is_finite() && v.uv[0].abs() <= 65504.0
                    && v.uv[1].is_finite() && v.uv[1].abs() <= 65504.0
                    && v.uv1[0].is_finite() && v.uv1[0].abs() <= 65504.0
                    && v.uv1[1].is_finite() && v.uv1[1].abs() <= 65504.0
                    && v.normal.iter().all(|&n| n.is_finite() && n.abs() <= 1.05)
                    && v.tangent.iter().all(|&t| t.is_finite() && t.abs() <= 1.05)
            });
        let q_verts: Vec<QuantizedVertex> = if can_quantize {
            p.vertices
                .iter()
                .map(|v| QuantizedVertex {
                    position: v.position,
                    normal: [q_snorm8(v.normal[0]), q_snorm8(v.normal[1]), q_snorm8(v.normal[2]), 0],
                    uv: [f32_to_f16(v.uv[0]), f32_to_f16(v.uv[1])],
                    feature_id: v.feature_id,
                    uv1: [f32_to_f16(v.uv1[0]), f32_to_f16(v.uv1[1])],
                    color: [q_unorm8(v.color[0]), q_unorm8(v.color[1]), q_unorm8(v.color[2]), q_unorm8(v.color[3])],
                    tangent: [q_snorm8(v.tangent[0]), q_snorm8(v.tangent[1]), q_snorm8(v.tangent[2]), q_snorm8(v.tangent[3])],
                })
                .collect()
        } else {
            Vec::new()
        };
        let vb: &[u8] = if can_quantize {
            bytemuck::cast_slice(&q_verts)
        } else {
            bytemuck::cast_slice(&p.vertices)
        };
        let use_u16 = p.vertices.len() <= 65536
            && p.indices.iter().all(|&idx| idx <= u16::MAX as u32);
        let u16_indices: Vec<u16> = if use_u16 {
            p.indices.iter().map(|&idx| idx as u16).collect()
        } else {
            Vec::new()
        };
        let (ib, index_format): (&[u8], wgpu::IndexFormat) = if use_u16 {
            (bytemuck::cast_slice(&u16_indices), wgpu::IndexFormat::Uint16)
        } else {
            (bytemuck::cast_slice(&p.indices), wgpu::IndexFormat::Uint32)
        };
        if vb.len() as u64 > self.device.limits().max_buffer_size
            || ib.len() as u64 > self.device.limits().max_buffer_size
        {
            return Err(RenderError("mesh exceeds buffer limit".into()));
        }
        let feature_count = p
            .vertices
            .iter()
            .map(|v| v.feature_id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or_else(|| RenderError("feature ID overflow".into()))?;
        let vertex = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("static vertices"),
                contents: vb,
                usage: wgpu::BufferUsages::VERTEX,
            });
        let index = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("static indices"),
                contents: ib,
                usage: wgpu::BufferUsages::INDEX,
            });
        let m = MaterialUniform {
            base_color: p.material.base_color,
            factors: [
                p.material.metallic,
                p.material.roughness,
                if p.material.alpha_blend {
                    -2.0
                } else {
                    p.material.alpha_mask.unwrap_or(-1.0)
                },
                if earth {
                    1.0
                } else if tileset {
                    2.0
                } else if unclipped_tileset {
                    3.0
                } else {
                    0.0
                },
            ],
            emissive_normal: [
                p.material.emissive[0],
                p.material.emissive[1],
                p.material.emissive[2],
                p.material.normal_scale,
            ],
            params: [
                p.material.occlusion_strength,
                p.material.pattern.as_ref().map_or(0., |p| p.thickness[0]),
                p.material.pattern.as_ref().map_or(0., |p| p.thickness[1]),
                p.material.pattern.as_ref().map_or(1., |p| p.cell_alpha),
            ],
            uv_sets: std::array::from_fn(|i| {
                p.material.textures[i].as_ref().map_or(0, |t| t.tex_coord)
            }),
            extras: [
                p.material.textures[4].as_ref().map_or(0, |t| t.tex_coord),
                u32::from(p.material.textures[2].is_some())
                    | (u32::from(p.material.face_forward) << 1)
                    | (u32::from(p.material.lambert) << 2)
                    | (u32::from(point && p.material.lambert) << 3)
                    | (u32::from(point) << 4)
                    | (u32::from(line) << 5),
                u32::from(p.material.unlit)
                    | (p.material.color_blend.map_or(0, |(_, m, _)| m & 3) << 1),
                p.material.pattern.as_ref().map_or(0, |p| p.kind),
            ],
            secondary: p.material.pattern.as_ref().map_or(
                [
                    p.material.clearcoat_factor,
                    p.material.clearcoat_roughness,
                    p.material.color_blend.map_or(0.0, |(_, _, a)| a),
                    p.material.silhouette_size,
                ],
                |p| p.secondary,
            ),
            pattern: p.material.pattern.as_ref().map_or(
                p.material.color_blend.map_or([0.; 4], |(c, _, _)| c),
                |p| [p.repeat[0], p.repeat[1], p.offset, p.axis as f32],
            ),
        };
        let mb = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("material factors"),
                contents: bytemuck::bytes_of(&m),
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let mut views: Vec<Option<std::sync::Arc<wgpu::TextureView>>> = Vec::new();
        let mut samplers = Vec::new();
        let mut texture_bytes = 0;
        let mut texture_refs = Vec::new();
        let mut get_or_upload_tex = |rgba: &[u8], w: u32, h: u32, srgb: bool, make: &dyn Fn() -> Result<(wgpu::TextureView, usize), RenderError>| -> Result<(std::sync::Arc<wgpu::TextureView>, u64, usize), RenderError> {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            w.hash(&mut hasher);
            h.hash(&mut hasher);
            srgb.hash(&mut hasher);
            rgba.hash(&mut hasher);
            let h64 = hasher.finish();
            let key = (h64, w, h, srgb);
            if let Some((arc, gbytes)) = self.texture_cache.get(&key).and_then(|(wk, gb)| wk.upgrade().map(|a| (a, *gb))) {
                return Ok((arc, h64, gbytes));
            }
            if self.texture_cache.len() > 2048 {
                self.texture_cache.retain(|_, (wk, _)| wk.strong_count() > 0);
            }
            let (view, gbytes) = make()?;
            let arc = std::sync::Arc::new(view);
            self.texture_cache.insert(key, (std::sync::Arc::downgrade(&arc), gbytes));
            Ok((arc, h64, gbytes))
        };
        for slot in 0..5 {
            if let Some(data) = texture.filter(|_| slot == 0) {
                let (arc, h64, gbytes) = get_or_upload_tex(&data.rgba, data.width, data.height, true, &|| color_texture(&self.device, &self.queue, data))?;
                texture_refs.push((h64, arc.clone(), gbytes));
                views.push(Some(arc));
                texture_bytes += gbytes;
                samplers.push(if tile_nearest {
                    self.tile_nearest_sampler.clone()
                } else if tile {
                    self.tile_sampler.clone()
                } else {
                    self.color_sampler.clone()
                });
            } else if let Some(t) = &p.material.textures[slot] {
                let srgb = slot == 0 || slot == 4;
                let key_bytes: &[u8] = if let Some((_, cb)) = &t.image.compressed { cb } else { &t.image.rgba };
                let (arc, h64, gbytes) = get_or_upload_tex(key_bytes, t.image.width, t.image.height, srgb, &|| pbr_texture(&self.device, &self.queue, &t.image, srgb))?;
                texture_refs.push((h64, arc.clone(), gbytes));
                views.push(Some(arc));
                texture_bytes += gbytes;
                samplers.push(texture_sampler(&self.device, t.sampler));
            } else {
                views.push(None);
                samplers.push(self.color_sampler.clone());
            }
        }
        let mut entries = vec![wgpu::BindGroupEntry {
            binding: 0,
            resource: mb.as_entire_binding(),
        }];
        for slot in 0..5 {
            entries.push(wgpu::BindGroupEntry {
                binding: 1 + slot as u32 * 2,
                resource: wgpu::BindingResource::TextureView(
                    views[slot].as_deref().unwrap_or(&self.white_texture),
                ),
            });
            entries.push(wgpu::BindGroupEntry {
                binding: 2 + slot as u32 * 2,
                resource: wgpu::BindingResource::Sampler(&samplers[slot]),
            });
        }
        let material = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("PBR material"),
            layout: &self.material_layout,
            entries: &entries,
        });
        let id = self.next_mesh;
        self.next_mesh = self
            .next_mesh
            .checked_add(1)
            .ok_or_else(|| RenderError("mesh ID overflow".into()))?;
        let variant = if point || p.material.double_sided {
            0
        } else if model.determinant() < 0.0 {
            2
        } else {
            1
        };
        self.render_dirty = true;
        let vertex_bytes = vb.len() + ib.len();
        Ok(GpuMesh {
            id,
            model,
            bytes: vertex_bytes + 128 + texture_bytes,
            vertex_bytes,
            texture_bytes,
            texture_refs,
            pickable,
            vertex,
            index,
            index_format,
            count: p.indices.len() as u32,
            material,
            variant,
            alpha_blend: p.material.alpha_blend,
            two_pass: p.material.two_pass,
            line,
            point,
            point_style: PointStyle::default(),
            screen: matches!(mode, UploadMode::Screen),
            wide_line: matches!(mode, UploadMode::WideLine),
            depth_fail: p.material.depth_fail,
            screen_distance: ScreenDistance::default(),
            screen_offset: [0.; 2],
            quantized: can_quantize,
            screen_rotation: 0.,
            center: if matches!(mode, UploadMode::Screen) {
                DVec3::ZERO
            } else {
                let mut min = DVec3::splat(f64::INFINITY);
                let mut max = DVec3::splat(f64::NEG_INFINITY);
                for v in &p.vertices {
                    let p = DVec3::from_array(v.position.map(f64::from));
                    min = min.min(p);
                    max = max.max(p);
                }
                (min + max) * 0.5
            },
            radius: if matches!(mode, UploadMode::Screen) || p.vertices.is_empty() {
                0.0
            } else {
                let mut min = DVec3::splat(f64::INFINITY);
                let mut max = DVec3::splat(f64::NEG_INFINITY);
                for v in &p.vertices {
                    let p = DVec3::from_array(v.position.map(f64::from));
                    min = min.min(p);
                    max = max.max(p);
                }
                let scale = model.x_axis.truncate().length()
                    .max(model.y_axis.truncate().length())
                    .max(model.z_axis.truncate().length())
                    .max(1e-6);
                ((max - min).length() * 0.5 * scale) as f32
            },
            feature_count,
            earth,
            z_index: 0,
            split_direction: 0,
            classification: false,
        })
    }

    /// Encodes and submits without blocking on GPU work or map completion.
    /// Uses paged dynamic uniform buffers and single-call batch uploads per page.
    pub fn render(
        &mut self,
        target: &wgpu::TextureView,
        camera: MathCamera,
        draws: &[&GpuMesh],
        pick: Option<(u32, u32)>,
    ) -> Result<(), RenderError> {
        self.render_with_ui(target, camera, draws, pick, None)
    }

    pub fn render_with_ui(
        &mut self,
        target: &wgpu::TextureView,
        camera: MathCamera,
        draws: &[&GpuMesh],
        pick: Option<(u32, u32)>,
        ui_fn: Option<&mut dyn FnMut(&egui::Context)>,
    ) -> Result<(), RenderError> {
        let total_timer = StageTimer::start();
        self.check_health()?;
        if self.width == 0 || self.height == 0 {
            return Ok(());
        }
        if camera.width != self.width || camera.height != self.height {
            return Err(RenderError("camera viewport mismatch".into()));
        }

        // Stage 1: Prepare & Sort
        let prepare_timer = StageTimer::start();
        let overlay = |m: &GpuMesh| {
            m.depth_fail
                || (m.screen
                    && m.screen_distance
                        .overlay(m.model.transform_point3(DVec3::ZERO).distance(camera.eye)))
        };
        let is_blend = |m: &GpuMesh| m.alpha_blend || (m.earth && self.globe_render.translucency_enabled);
        let mut ordered = draws.to_vec();
        ordered.sort_by(|a, b| {
            overlay(a)
                .cmp(&overlay(b))
                .then_with(|| is_blend(a).cmp(&is_blend(b)))
                .then_with(|| a.z_index.cmp(&b.z_index))
                .then_with(|| {
                    if is_blend(a) {
                        let depth = |m: &GpuMesh| {
                            -(camera.camera_to_ecef.transpose()
                                * (m.model.transform_point3(m.center) - camera.eye))
                                .z
                        };
                        depth(b).total_cmp(&depth(a))
                    } else {
                        (
                            a.quantized,
                            a.line,
                            a.point,
                            a.variant,
                            &a.material as *const wgpu::BindGroup as usize,
                        )
                            .cmp(&(
                                b.quantized,
                                b.line,
                                b.point,
                                b.variant,
                                &b.material as *const wgpu::BindGroup as usize,
                            ))
                    }
                })
        });
        let draws = ordered.as_slice();
        let overlays = draws.iter().map(|m| overlay(m)).collect::<Vec<_>>();
        let prepare_duration = prepare_timer.elapsed();

        // Stage 2: Uniform batch pack & upload
        let uniform_timer = StageTimer::start();
        // Dynamically ensure capacity without hard 4096 cap
        self.paged_uniforms
            .ensure_capacity(&self.device, &self.object_layout, draws.len());
        self.paged_uniforms.begin_frame();

        let light_ecef = if let Some(dir) = self.globe_render.light_direction {
            DVec3::new(dir[0], dir[1], dir[2])
                .try_normalize()
                .unwrap_or_else(|| compute_sun_direction_ecef(self.clock_time))
        } else {
            compute_sun_direction_ecef(self.clock_time)
        };
        let sun = (camera.camera_to_ecef.transpose() * light_ecef)
            .as_vec3()
            .extend(0.0)
            .to_array();
        let zenith_eye = (camera.camera_to_ecef.transpose()
            * camera.eye.try_normalize().unwrap_or(DVec3::Z))
        .as_vec3();
        let altitude = (camera.eye.length() - 6_378_137.0).max(0.0) as f32;
        let c2e = camera.camera_to_ecef;
        let eye_pos = camera.eye.as_vec3();
        let (tr_en, tr_near, tr_near_a, tr_far, tr_far_a) =
            if self.globe_render.show && self.globe_render.translucency_enabled {
            if let Some([n, na, f, fa]) = self.globe_render.front_face_alpha_by_distance {
                (1.0, n, na, f, fa)
            } else {
                (1.0, 0.0, self.globe_render.front_face_alpha, 1.0, self.globe_render.front_face_alpha)
            }
        } else {
            (0.0, 0.0, 1.0, 1.0, 1.0)
        };
        let mut clip_params = [0.0f32; 4];
        let mut clip_edge_style = [1.0f32; 4];
        let mut clip_planes = [[0.0f32; 4]; 32];
        if let Some(cfg) = self
            .clipping_planes
            .as_ref()
            .or(self.globe_render.clipping_planes.as_ref())
        {
            let is_union = cfg.union_clipping_regions.unwrap_or(cfg.union);
            let target_mode = if cfg.model_clipping_only {
                3.0f32
            } else {
                match cfg.target.as_deref() {
                    Some("globe") | Some("terrain") => 2.0f32,
                    Some("model") | Some("models") | Some("tileset") | Some("3dtiles") => 3.0f32,
                    _ => 1.0f32,
                }
            };
            clip_edge_style = cfg.edge_color;
            let cam_r = camera.camera_to_ecef.transpose();
            let mut raw_planes: Vec<(DVec3, f64)> = Vec::new();

            if let Some(poly) = &cfg.polygon_degrees {
                let n = poly.len();
                let pts: Vec<DVec3> = poly
                    .iter()
                    .filter_map(|p| {
                        Cartesian3::from_radians(
                            p[0].to_radians(),
                            p[1].to_radians(),
                            Some(0.0),
                            Some(&Ellipsoid::WGS84),
                        )
                        .ok()
                        .map(|c| DVec3::new(c.x, c.y, c.z))
                    })
                    .collect();
                if pts.len() == n && n > 0 {
                    let centroid = pts.iter().copied().sum::<DVec3>() / (n as f64);
                    for i in 0..n {
                        let v1 = pts[i];
                        let v2 = pts[(i + 1) % n];
                        let c = v1.cross(v2);
                        if let Some(norm_c) = c.try_normalize() {
                            let n_cand = -norm_c;
                            let n_plane = if n_cand.dot(centroid) <= 0.0 {
                                n_cand
                            } else {
                                norm_c
                            };
                            raw_planes.push((n_plane, 0.0));
                        }
                    }
                }
            } else if let Some(center_deg) = cfg.model_matrix_degrees {
                if let Ok(origin_cart) = Cartesian3::from_radians(
                    center_deg[0].to_radians(),
                    center_deg[1].to_radians(),
                    Some(center_deg[2]),
                    Some(&Ellipsoid::WGS84),
                ) {
                    let origin = DVec3::new(origin_cart.x, origin_cart.y, origin_cart.z);
                    if let Ok(enu_mat) =
                        FixedFrameTransforms::east_north_up_to_fixed_frame(origin_cart, Some(Ellipsoid::WGS84))
                    {
                        let hpr_rot = if let Some(hpr) = cfg.heading_pitch_roll {
                            DMat3::from_euler(EulerRot::ZYX, hpr[0], hpr[1], hpr[2])
                        } else {
                            DMat3::IDENTITY
                        };
                        let frame = linear_part(DMat4::from(enu_mat)) * hpr_rot;
                        for p in &cfg.planes {
                            let n_loc = DVec3::new(p[0], p[1], p[2]);
                            if let Some(n_ecef) = (frame * n_loc).try_normalize() {
                                let d_ecef = p[3] - n_ecef.dot(origin);
                                raw_planes.push((n_ecef, d_ecef));
                            }
                        }
                    }
                }
            } else {
                for p in &cfg.planes {
                    let n = DVec3::new(p[0], p[1], p[2]);
                    if let Some(n_norm) = n.try_normalize() {
                        raw_planes.push((n_norm, p[3]));
                    }
                }
            }

            let count = raw_planes.len().min(32);
            for i in 0..count {
                let (n_ecef, d_ecef) = raw_planes[i];
                let n_eye = (cam_r * n_ecef).try_normalize().unwrap_or(DVec3::X);
                let d_eye = d_ecef + n_ecef.dot(camera.eye);
                clip_planes[i] = [n_eye.x as f32, n_eye.y as f32, n_eye.z as f32, d_eye as f32];
            }
            clip_params = [
                count as f32,
                if is_union { 1.0 } else { 0.0 },
                cfg.edge_width,
                target_mode,
            ];
        }

        let global = GlobalUniform {
            projection: camera
                .projection()
                .map_err(|e| RenderError(e.to_string()))?
                .to_cols_array_2d(),
            sun_direction_eye: [sun[0], sun[1], sun[2], self.globe_render.ibl_intensity],
            viewport_exposure: [
                self.width as f32,
                self.height as f32,
                self.globe_render.exposure.unwrap_or(1.0),
                if self.globe_render.sky_atmosphere_show { 1.0 } else { -1.0 },
            ],
            sky_zenith_eye: [zenith_eye.x, zenith_eye.y, zenith_eye.z, altitude],
            eye_to_ecef_x: [c2e.x_axis.x as f32, c2e.x_axis.y as f32, c2e.x_axis.z as f32, eye_pos.x],
            eye_to_ecef_y: [c2e.y_axis.x as f32, c2e.y_axis.y as f32, c2e.y_axis.z as f32, eye_pos.y],
            eye_to_ecef_z: [c2e.z_axis.x as f32, c2e.z_axis.y as f32, c2e.z_axis.z as f32, eye_pos.z],
            globe_limit_rect: self
                .globe_render
                .cartographic_limit_rect
                .unwrap_or([1.0, 1.0, -1.0, -1.0]),
            globe_color_to_alpha: self
                .globe_render
                .color_to_alpha
                .unwrap_or([0.0, 0.0, 0.0, -1.0]),
            globe_base_color: self.globe_render.globe_base_color,
            globe_translucency: [tr_en, tr_near, tr_near_a, tr_far],
            globe_translucency2: [
                tr_far_a,
                self.globe_render.front_face_alpha,
                self.globe_render.vertical_exaggeration,
                self.globe_render.vertical_exaggeration_relative_height,
            ],
            globe_imagery_adj: self.globe_render.imagery_adjustment,
            globe_imagery_adj2: [
                self.globe_render.imagery_gamma,
                (if self.globe_render.enable_lighting { 1.0 } else { 0.0 })
                    + (if self.globe_render.show_ground_atmosphere { 2.0 } else { 0.0 })
                    + (if !self.globe_render.show { 4.0 } else { 0.0 }),
                self.globe_render.elevation_ramp_mode,
                self.globe_render.contour_spacing,
            ],
            shadow_matrix: if self.globe_render.shadows {
                let mut bmin = glam::Vec3::splat(f32::INFINITY);
                let mut bmax = glam::Vec3::splat(f32::NEG_INFINITY);
                let mut count = 0usize;
                for m in draws.iter() {
                    if !m.earth && !m.screen && !m.line && !m.point && !m.alpha_blend {
                        let world_center = m.model.transform_point3(m.center);
                        let p = (camera.camera_to_ecef.transpose() * (world_center - camera.eye))
                            .as_vec3();
                        if p.is_finite() && p.length() < 2_500.0 && m.radius <= 500.0 {
                            let r = glam::Vec3::splat(m.radius.max(1.0));
                            bmin = bmin.min(p - r);
                            bmax = bmax.max(p + r);
                            count += 1;
                        }
                    }
                }
                let (center, max_r) = if count > 0 {
                    let c = (bmin + bmax) * 0.5;
                    let r = ((bmax - bmin).length() * 0.5).clamp(60.0, 600.0);
                    (c, r)
                } else {
                    (glam::Vec3::new(0.0, 0.0, -50.0), 80.0)
                };
                let ldir = glam::Vec3::new(sun[0], sun[1], sun[2]).normalize_or_zero();
                let light_eye = center + ldir * (max_r * 2.0);
                let up = if ldir.y.abs() > 0.99 { glam::Vec3::X } else { glam::Vec3::Y };
                let lv = glam::Mat4::look_at_rh(light_eye, center, up);
                let lp = glam::Mat4::orthographic_rh(-max_r, max_r, -max_r, max_r, 0.1, max_r * 4.0);
                (lp * lv).to_cols_array_2d()
            } else {
                glam::Mat4::IDENTITY.to_cols_array_2d()
            },
            shadow_params: [
                if self.globe_render.shadows { 1.0 } else { 0.0 },
                0.3_f32.powf(2.2),
                1.0 / 1024.0,
                0.0,
            ],
            clipping_params: clip_params,
            clipping_edge_style: clip_edge_style,
            clipping_planes: clip_planes,
            drape_rect: self.drape_rect,
            sky_shift: self.globe_render.sky_atmosphere_shift,
        };
        self.queue
            .write_buffer(&self.global_buffer, 0, bytemuck::bytes_of(&global));

        let mut next_id = 1u32;
        let mut ranges = Vec::new();
        for (i, mesh) in draws.iter().enumerate() {
            let mv = relative_model_view(mesh.model, camera.eye, camera.camera_to_ecef);
            let normal = linear_part(mv.as_dmat4()).inverse().transpose();
            let base = if mesh.pickable {
                let b = next_id;
                next_id = next_id
                    .checked_add(mesh.feature_count)
                    .ok_or_else(|| RenderError("frame pick ID overflow".into()))?;
                ranges.push(PickRange {
                    base: b,
                    count: mesh.feature_count,
                    mesh: mesh.id,
                });
                b
            } else {
                0
            };
            let selected = self
                .selected
                .filter(|s| s.mesh == mesh.id)
                .map_or(u32::MAX, |s| s.feature);
            let screen_factors = if mesh.screen {
                mesh.screen_distance.evaluate(
                    mesh.model
                        .transform_point3(DVec3::ZERO)
                        .distance(camera.eye),
                )
            } else {
                [1.; 3]
            };
            let object = ObjectUniform {
                screen_params: if mesh.point {
                    [
                        mesh.point_style.size,
                        mesh.point_style.geometric_error.unwrap_or(-1.0),
                        mesh.point_style.maximum_attenuation,
                        (u32::from(mesh.point_style.normal_shading)
                            | (u32::from(mesh.point_style.back_face_culling) << 1))
                            as f32,
                    ]
                } else {
                    [
                        mesh.screen_offset[0],
                        mesh.screen_offset[1],
                        mesh.screen_rotation.cos(),
                        mesh.screen_rotation.sin(),
                    ]
                },
                model_view_relative: mv.to_cols_array_2d(),
                normal_col0: normal.x_axis.as_vec3().extend(screen_factors[0]).to_array(),
                normal_col1: normal
                    .y_axis
                    .as_vec3()
                    .extend(screen_factors[1] * screen_factors[2])
                    .to_array(),
                normal_col2: normal
                    .z_axis
                    .as_vec3()
                    .extend(if mesh.screen {
                        mesh.screen_distance.offset_scale(
                            mesh.model
                                .transform_point3(DVec3::ZERO)
                                .distance(camera.eye),
                        )
                    } else {
                        1.
                    })
                    .to_array(),
                feature_params: [
                    base,
                    selected,
                    mesh.pickable as u32,
                    if mesh.screen {
                        2
                    } else if mesh.wide_line {
                        3
                    } else {
                        u32::from(mesh.line)
                    },
                ],
            };
            self.paged_uniforms.write_slot(i, &object);
        }
        // Single batch upload per active page instead of per-draw write_buffer calls
        self.paged_uniforms.upload_all(&self.queue);
        let uniform_upload_duration = uniform_timer.elapsed();

        // Stage 3: Pass encoding
        let pass_timer = StageTimer::start();
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame"),
            });
        if self.globe_render.shadows {
            use std::hash::{Hash, Hasher};
            let mut sh = std::collections::hash_map::DefaultHasher::new();
            for v in camera.eye.to_array() { v.to_bits().hash(&mut sh); }
            for v in camera.camera_to_ecef.to_cols_array() { v.to_bits().hash(&mut sh); }
            if let Some(ld) = self.globe_render.light_direction {
                for v in ld { v.to_bits().hash(&mut sh); }
            }
            draws.len().hash(&mut sh);
            let shadow_key = sh.finish();
            if self.render_dirty || self.last_shadow_key != Some(shadow_key) {
                self.last_shadow_key = Some(shadow_key);
                let mut sp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("shadow pass"),
                    color_attachments: &[],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &self.shadow_view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                sp.set_bind_group(0, &self.shadow_global_group, &[]);
                let mut last_q: Option<bool> = None;
                for (i, mesh) in draws.iter().enumerate() {
                    if mesh.earth || mesh.screen || mesh.line || mesh.point || mesh.alpha_blend {
                        continue;
                    }
                    if last_q != Some(mesh.quantized) {
                        sp.set_pipeline(if mesh.quantized { &self.shadow_pipeline_q } else { &self.shadow_pipeline });
                        last_q = Some(mesh.quantized);
                    }
                    let (page_idx, offset) = self.paged_uniforms.slot_location(i);
                    let page_bg = &self.paged_uniforms.pages[page_idx].bind_group;
                    sp.set_bind_group(1, page_bg, &[offset]);
                    sp.set_vertex_buffer(0, mesh.vertex.slice(..));
                    sp.set_index_buffer(mesh.index.slice(..), mesh.index_format);
                    sp.draw_indexed(0..mesh.count, 0, 0..1);
                }
            }
        } else {
            self.last_shadow_key = None;
        }
        if self.post_process.enabled() {
            let needs_alloc = self
                .post_color
                .as_ref()
                .is_none_or(|(_, w, h)| *w != self.width || *h != self.height)
                || self.post_group.is_none();
            if needs_alloc {
                let tex = attachment(
                    &self.device,
                    self.width,
                    self.height,
                    self.format,
                    wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                );
                let view = tex.create_view(&Default::default());
                let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("post process group"),
                    layout: &self.post_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(&view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(&self.depth),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::Sampler(&self.color_sampler),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: self.post_uniform.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 4,
                            resource: wgpu::BindingResource::TextureView(&self.edl_depth),
                        },
                    ],
                });
                self.post_color = Some((view, self.width, self.height));
                self.post_group = Some(group);
            }
            let mut flag = 0u32;
            if self.post_process.bloom {
                flag |= 1;
            }
            if self.post_process.depth_of_field {
                flag |= 2;
            }
            if self.post_process.ambient_occlusion {
                flag |= 4;
            }
            if self.post_process.fog {
                flag |= 8;
            }
            if self.post_process.black_and_white {
                flag |= 16;
            }
            if self.post_process.brightness.is_some() {
                flag |= 32;
            }
            if self.post_process.ao_only {
                flag |= 64;
            }
            if self.post_process.edl && draws.iter().any(|m| m.point) {
                flag |= 128;
            }
            if self.post_process.mosaic {
                flag |= 256;
            }
            if self.post_process.lens_flare {
                flag |= 512;
            }
            let uniform = PostUniform {
                flags: [flag, self.width, self.height, self.post_process.mosaic_block_size.round().max(1.0) as u32],
                bloom_bw: [
                    self.post_process.bloom_intensity,
                    self.post_process.bloom_threshold,
                    self.post_process.bw_gradations,
                    self.post_process.brightness.unwrap_or(0.0),
                ],
                dof_ao: [
                    self.post_process.focal_distance,
                    self.post_process.dof_delta,
                    self.post_process.ao_intensity,
                    camera.near as f32,
                ],
                fog_color: [
                    self.post_process.fog_color[0],
                    self.post_process.fog_color[1],
                    self.post_process.fog_color[2],
                    self.post_process.fog_density,
                ],
                edl: [
                    self.post_process.edl_strength,
                    self.post_process.edl_radius,
                    self.post_process.lens_flare_intensity,
                    self.post_process.lens_flare_halo_width,
                ],
                fog_by_distance: self.post_process.fog_by_distance,
            };
            self.queue
                .write_buffer(&self.post_uniform, 0, bytemuck::bytes_of(&uniform));
            let post_view = self.post_color.as_ref().unwrap().0.clone();
            self.pass(
                &mut encoder,
                &post_view,
                &self.depth,
                draws,
                PassOptions {
                    pick: false,
                    scissor: None,
                    overlays: &overlays,
                    camera: Some(&camera),
                },
            );
            if draws.iter().any(|m| m.classification) {
                self.classification_pass(&mut encoder, &post_view, draws);
            }
            if (flag & 128) != 0 {
                let mut ep = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("edl point depth pass"),
                    color_attachments: &[],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &self.edl_depth,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(0.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });
                ep.set_pipeline(&self.edl_depth_pipeline);
                ep.set_bind_group(0, &self.global_group, &[]);
                for (i, mesh) in draws.iter().enumerate() {
                    if !mesh.point {
                        continue;
                    }
                    let (page_idx, offset) = self.paged_uniforms.slot_location(i);
                    let page_bg = &self.paged_uniforms.pages[page_idx].bind_group;
                    ep.set_bind_group(1, page_bg, &[offset]);
                    ep.set_bind_group(2, &mesh.material, &[]);
                    ep.set_vertex_buffer(0, mesh.vertex.slice(..));
                    ep.draw(0..6, 0..mesh.count);
                }
            }
            let mut pp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("post process pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });
            pp.set_pipeline(&self.post_pipeline);
            pp.set_bind_group(0, self.post_group.as_ref().unwrap(), &[]);
            pp.draw(0..3, 0..1);
        } else {
            self.pass(
                &mut encoder,
                target,
                &self.depth,
                draws,
                PassOptions {
                    pick: false,
                    scissor: None,
                    overlays: &overlays,
                    camera: Some(&camera),
                },
            );
            if draws.iter().any(|m| m.classification) {
                self.classification_pass(&mut encoder, target, draws);
            }
        }
        let position = pick
            .filter(|(x, y)| *x < self.width && *y < self.height)
            .filter(|_| self.pending.is_none());
        let readback = position.map(|(x, y)| {
            self.pass(
                &mut encoder,
                &self.pick_view,
                &self.pick_depth,
                draws,
                PassOptions {
                    pick: true,
                    scissor: Some((x, y)),
                    overlays: &overlays,
                    camera: None,
                },
            );
            let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("1x1 ID readback"),
                size: 256,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.pick_texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x, y, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyBufferInfo {
                    buffer: &buffer,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(256),
                        rows_per_image: Some(1),
                    },
                },
                wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
            );
            buffer
        });
        let egui_cmds = if let Some(ui) = ui_fn {
            self.egui.draw_into(
                &self.device,
                &self.queue,
                &mut encoder,
                target,
                self.width,
                self.height,
                ui,
            )
        } else {
            Vec::new()
        };
        let pass_encode_duration = pass_timer.elapsed();

        // Stage 4: Submit
        let submit_timer = StageTimer::start();
        self.queue.submit(egui_cmds.into_iter().chain(std::iter::once(encoder.finish())));
        let submit_duration = submit_timer.elapsed();

        if let Some(buffer) = readback {
            let (tx, rx) = mpsc::channel();
            buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
                let _ = tx.send(r);
            });
            self.pending = Some(PendingPick {
                buffer,
                receiver: rx,
                ranges,
                epoch: self.device_context.epoch,
            });
        }

        // Metrics recording
        let mut triangles_count = 0u64;
        let mut lines_count = 0u64;
        let mut draw_calls = 0u32;
        let mut vertex_bytes = 0usize;
        let mut texture_bytes = 0usize;
        let mut seen_textures = std::collections::HashSet::new();
        for m in draws {
            draw_calls += if m.two_pass && m.alpha_blend && !m.line && !m.point {
                2
            } else {
                1
            };
            if m.line {
                lines_count += (m.count / 2) as u64;
            } else if !m.point {
                triangles_count += (m.count / 3) as u64;
            }
            vertex_bytes += m.vertex_bytes;
            for (tex_id, _, tex_bytes) in &m.texture_refs {
                if seen_textures.insert(*tex_id) {
                    texture_bytes += *tex_bytes;
                }
            }
        }

        let stats = FrameStats {
            prepare_duration,
            uniform_upload_duration,
            pass_encode_duration,
            submit_duration,
            total_cpu_duration: total_timer.elapsed(),
            gpu_time_ms: None,
            draw_calls,
            triangles_drawn: triangles_count,
            lines_drawn: lines_count,
            object_count: draws.len() as u32,
            uniform_pages: self.paged_uniforms.pages.len(),
            resident_mesh_bytes: vertex_bytes,
            resident_texture_bytes: texture_bytes,
            uniform_buffer_bytes: self.paged_uniforms.total_gpu_bytes(),
        };
        self.metrics_history.push(stats);
        self.render_dirty = false;

        Ok(())
    }

    fn classification_pass(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        draws: &[&GpuMesh],
    ) {
        let needs_alloc = self
            .class_tex
            .as_ref()
            .is_none_or(|(_, w, h)| *w != self.width || *h != self.height)
            || self.class_count_tex.is_none()
            || self.class_group.is_none();
        if needs_alloc {
            let tex = attachment(
                &self.device,
                self.width,
                self.height,
                wgpu::TextureFormat::Rgba16Float,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            );
            let view = tex.create_view(&Default::default());
            let count_tex = attachment(
                &self.device,
                self.width,
                self.height,
                wgpu::TextureFormat::Rgba16Float,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            );
            let count_view = count_tex.create_view(&Default::default());
            let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("classification composite group"),
                layout: &self.class_composite_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&self.depth),
                    },
                    wgpu::BindGroupEntry {
                        binding: 5,
                        resource: wgpu::BindingResource::TextureView(&count_view),
                    },
                ],
            });
            self.class_tex = Some((view, self.width, self.height));
            self.class_count_tex = Some(count_view);
            self.class_group = Some(group);
        }
        if (!self.globe_render.depth_test_against_terrain || self.globe_render.translucency_enabled)
            && self.globe_render.show
            && draws.iter().any(|m| m.earth)
        {
            let mut ep = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("earth classification depth pass"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            ep.set_bind_group(0, &self.global_group, &[]);
            for (i, m) in draws.iter().enumerate() {
                if !m.earth {
                    continue;
                }
                ep.set_pipeline(if m.quantized { &self.earth_depth_pipeline_q } else { &self.earth_depth_pipeline });
                let (page_idx, offset) = self.paged_uniforms.slot_location(i);
                let page = &self.paged_uniforms.pages[page_idx];
                ep.set_bind_group(1, &page.bind_group, &[offset]);
                ep.set_bind_group(2, &m.material, &[]);
                ep.set_vertex_buffer(0, m.vertex.slice(..));
                ep.set_index_buffer(m.index.slice(..), m.index_format);
                ep.draw_indexed(0..m.count, 0, 0..1);
            }
        }
        let class_view = self.class_tex.as_ref().unwrap().0.clone();
        let count_view = self.class_count_tex.as_ref().unwrap().clone();
        {
            let mut cp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("classification volume pass"),
                color_attachments: &[
                    Some(wgpu::RenderPassColorAttachment {
                        view: &class_view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                            store: wgpu::StoreOp::Store,
                        },
                    }),
                    Some(wgpu::RenderPassColorAttachment {
                        view: &count_view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                            store: wgpu::StoreOp::Store,
                        },
                    }),
                ],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            cp.set_bind_group(0, &self.global_group, &[]);
            for (i, m) in draws.iter().enumerate() {
                if !m.classification {
                    continue;
                }
                let (page_idx, offset) = self.paged_uniforms.slot_location(i);
                let page = &self.paged_uniforms.pages[page_idx];
                cp.set_bind_group(1, &page.bind_group, &[offset]);
                cp.set_bind_group(2, &m.material, &[]);
                cp.set_vertex_buffer(0, m.vertex.slice(..));
                cp.set_index_buffer(m.index.slice(..), m.index_format);
                cp.set_pipeline(if m.quantized { &self.class_back_pipeline_q } else { &self.class_back_pipeline });
                cp.draw_indexed(0..m.count, 0, 0..1);
                cp.set_pipeline(if m.quantized { &self.class_front_pipeline_q } else { &self.class_front_pipeline });
                cp.draw_indexed(0..m.count, 0, 0..1);
            }
        }
        let mut comp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("classification composite pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            ..Default::default()
        });
        comp.set_pipeline(&self.class_composite_pipeline);
        comp.set_bind_group(0, self.class_group.as_ref().unwrap(), &[]);
        comp.draw(0..3, 0..1);
    }

    fn pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        depth: &wgpu::TextureView,
        draws: &[&GpuMesh],
        options: PassOptions<'_>,
    ) {
        let PassOptions {
            pick,
            scissor,
            overlays,
            camera,
        } = options;
        let frustum = camera.and_then(|cam| {
            if cam.fovy > 0.0 && cam.height > 0 {
                let half_h = (cam.fovy * 0.5).tan();
                let half_w = half_h * (cam.width as f64 / cam.height as f64);
                let sec_x = (1.0 + half_w * half_w).sqrt();
                let sec_y = (1.0 + half_h * half_h).sqrt();
                Some((cam, half_w, half_h, sec_x, sec_y))
            } else {
                None
            }
        });
        let clear = if pick {
            wgpu::Color::TRANSPARENT
        } else {
            wgpu::Color::BLACK
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(if pick { "ID pass" } else { "color pass" }),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        if let Some((x, y)) = scissor {
            pass.set_scissor_rect(x, y, 1, 1);
        }
        pass.set_bind_group(0, &self.global_group, &[]);
        if !pick {
            pass.set_pipeline(&self.sky_pipeline);
            pass.draw(0..3, 0..1);
        }
        let split_x = ((self.split_position.clamp(0.0, 1.0) * self.width as f32).round() as u32)
            .min(self.width);
        let order: Vec<usize> = if !pick && self.globe_render.translucency_enabled {
            let mut v = Vec::with_capacity(draws.len());
            v.extend((0..draws.len()).filter(|&i| !draws[i].earth && !draws[i].alpha_blend));
            v.extend((0..draws.len()).filter(|&i| draws[i].earth));
            v.extend((0..draws.len()).filter(|&i| !draws[i].earth && draws[i].alpha_blend));
            v
        } else if !pick && !self.globe_render.depth_test_against_terrain {
            let mut v = Vec::with_capacity(draws.len());
            v.extend((0..draws.len()).filter(|&i| draws[i].earth));
            v.extend((0..draws.len()).filter(|&i| !draws[i].earth));
            v
        } else {
            (0..draws.len()).collect()
        };
        let mut last_split: i8 = 127;
        let mut last_pipeline: Option<*const wgpu::RenderPipeline> = None;
        let mut last_material: Option<*const wgpu::BindGroup> = None;
        for i in order {
            let m = draws[i];
            if m.classification && !pick {
                continue;
            }
            if m.earth && !self.globe_render.show {
                continue;
            }
            if let Some((cam, half_w, half_h, sec_x, sec_y)) = frustum {
                if !m.earth && !m.screen && !overlays[i] && m.radius > 0.0 && m.radius < 1_000_000.0 {
                    let wc = m.model.transform_point3(m.center);
                    let eye_pos = cam.camera_to_ecef.transpose() * (wc - cam.eye);
                    let r = (m.radius as f64) * 1.15;
                    let z_neg = -eye_pos.z;
                    if z_neg + r < cam.near
                        || eye_pos.x.abs() > z_neg.max(0.0) * half_w + r * sec_x
                        || eye_pos.y.abs() > z_neg.max(0.0) * half_h + r * sec_y
                    {
                        continue;
                    }
                }
            }
            if scissor.is_none() {
                let sd = if m.split_direction < 0 { -1 } else if m.split_direction > 0 { 1 } else { 0 };
                if sd != last_split {
                    if sd < 0 {
                        if split_x == 0 {
                            continue;
                        }
                        pass.set_scissor_rect(0, 0, split_x, self.height);
                    } else if sd > 0 {
                        let w = self.width.saturating_sub(split_x);
                        if w == 0 {
                            continue;
                        }
                        pass.set_scissor_rect(split_x, 0, w, self.height);
                    } else {
                        pass.set_scissor_rect(0, 0, self.width, self.height);
                    }
                    last_split = sd;
                }
            }
            let blend = m.alpha_blend || (m.earth && self.globe_render.translucency_enabled);
            let key = PipelineKey {
                pick,
                blend,
                line: m.line,
                point: m.point,
                variant: if m.earth {
                    if self.globe_render.back_face_culling { 1 } else { 0 }
                } else {
                    m.variant
                },
                overlay: overlays[i],
                no_depth_write: (m.z_index != 0
                    || (m.earth && !self.globe_render.depth_test_against_terrain))
                    && !pick
                    && !blend
                    && !overlays[i]
                    && !m.line
                    && !m.point,
                quantized: m.quantized,
            };
            let chosen_pipeline = if !pick && !m.earth && !m.line && !m.point && !m.screen {
                if let Some((cp, cp_q)) = self.active_custom_shader.and_then(|k| self.custom_shaders.get(&k)) {
                    Some(if m.quantized { cp_q } else { cp })
                } else {
                    self.pipeline_cache.get(&key)
                }
            } else {
                self.pipeline_cache.get(&key)
            };
            if let Some(pipeline) = chosen_pipeline {
                let ptr: *const wgpu::RenderPipeline = pipeline;
                if last_pipeline != Some(ptr) {
                    pass.set_pipeline(pipeline);
                    last_pipeline = Some(ptr);
                }
            }
            let (page_idx, offset) = self.paged_uniforms.slot_location(i);
            let page = &self.paged_uniforms.pages[page_idx];
            pass.set_bind_group(1, &page.bind_group, &[offset]);
            let mat_ptr: *const wgpu::BindGroup = &m.material;
            if last_material != Some(mat_ptr) {
                pass.set_bind_group(2, &m.material, &[]);
                last_material = Some(mat_ptr);
            }
            pass.set_vertex_buffer(0, m.vertex.slice(..));
            pass.set_index_buffer(m.index.slice(..), m.index_format);
            if m.two_pass && m.alpha_blend && !m.line && !m.point {
                let two_pass_key = PipelineKey {
                    pick,
                    blend: true,
                    line: false,
                    point: false,
                    variant: if m.variant == 2 { 4 } else { 3 },
                    overlay: overlays[i],
                    no_depth_write: false,
                    quantized: m.quantized,
                };
                if let Some(p2) = self.pipeline_cache.get(&two_pass_key) {
                    pass.set_pipeline(p2);
                    last_pipeline = Some(p2);
                }
                pass.draw_indexed(0..m.count, 0, 0..1);
                let front_key = if key.variant == 0 {
                    PipelineKey { variant: 1, ..key }
                } else {
                    key
                };
                if let Some(pipeline) = self.pipeline_cache.get(&front_key) {
                    pass.set_pipeline(pipeline);
                    last_pipeline = Some(pipeline);
                }
            }
            if m.point {
                pass.draw(0..6, 0..m.count);
            } else {
                pass.draw_indexed(0..m.count, 0, 0..1);
            }
        }
    }

    /// None=pending; Some(None)=miss or resize invalidation; Some(Some)=stable ID.
    pub fn poll_pick(&mut self) -> Option<Option<FeatureRef>> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = self.device.poll(wgpu::PollType::Poll);
        }
        let p = self.pending.take()?;
        let (res, remaining) = p.poll(self.device_context.epoch);
        self.pending = remaining;
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cesium_formats::Vertex;

    #[test]
    fn shader_and_layout() {
        let shader = naga::front::wgsl::parse_str(include_str!("shaders/mesh.wgsl")).unwrap();
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&shader)
        .unwrap();
        assert_eq!(std::mem::offset_of!(ObjectUniform, feature_params), 112);
        assert_eq!(std::mem::offset_of!(Vertex, feature_id), 32);
    }

    #[test]
    fn sky_shader_validates() {
        let sky = naga::front::wgsl::parse_str(include_str!("shaders/sky.wgsl")).unwrap();
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&sky)
        .unwrap();
    }

    #[test]
    fn sun_direction_ecef_fallback_and_ephemeris() {
        let ref_unix = 1_703_512_800.0;
        let expected = compute_sun_direction_ecef(ref_unix);
        assert!((expected.length() - 1.0).abs() < 1e-12);
        assert!(expected.x > 0.7, "expected.x = {}", expected.x);
        assert!(expected.y < -0.3, "expected.y = {}", expected.y);
        assert!(expected.z < -0.35, "expected.z = {}", expected.z);

        assert_eq!(compute_sun_direction_ecef(0.0), expected);
        assert_eq!(compute_sun_direction_ecef(12345.0), expected);
        assert_eq!(compute_sun_direction_ecef(f64::NAN), expected);
        assert_eq!(compute_sun_direction_ecef(f64::INFINITY), expected);

        let equinox = compute_sun_direction_ecef(1_648_035_102.342);
        assert!((equinox.length() - 1.0).abs() < 1e-12);
        assert!(equinox.z.abs() < 0.05, "equinox.z = {}", equinox.z);
    }

    fn wait(r: &Renderer) {
        r.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: Some(std::time::Duration::from_secs(30)),
            })
            .unwrap();
    }

    fn pixel(r: &Renderer, texture: &wgpu::Texture) -> [u8; 4] {
        pixel_at(r, texture, 32, 32)
    }

    fn pixel_at(r: &Renderer, texture: &wgpu::Texture, x: u32, y: u32) -> [u8; 4] {
        let buffer = r.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("test pixel"),
            size: 256,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = r.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(256),
                    rows_per_image: Some(1),
                },
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        r.queue.submit([encoder.finish()]);
        let (tx, rx) = mpsc::channel();
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                tx.send(result).unwrap();
            });
        wait(r);
        rx.recv().unwrap().unwrap();
        let view = buffer.slice(..).get_mapped_range().unwrap();
        let out = [view[0], view[1], view[2], view[3]];
        drop(view);
        buffer.unmap();
        out
    }

    #[test]
    #[ignore = "requires a native GPU or Mesa Vulkan software adapter"]
    fn paged_uniforms_dynamic_allocation_beyond_4096() {
        pollster::block_on(async {
            let inst = instance();
            let (_, device, queue) = device(&inst, None).await.unwrap();
            let mut r =
                Renderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb, 64, 64).unwrap();
            let mut p = cesium_formats::decode_content(
                include_bytes!("../../../tests/fixtures/triangle.glb"),
                &Default::default(),
            )
            .unwrap()
            .primitives
            .remove(0);
            p.material.unlit = true;
            let mesh = r.upload(&p, DMat4::IDENTITY, false).unwrap();

            // Create 5000 draw references (exceeding original 4096 slots limit)
            let mut draws = Vec::with_capacity(5000);
            for _ in 0..5000 {
                draws.push(&mesh);
            }

            let camera = MathCamera::look_at(
                DVec3::new(0., 20., 100.),
                DVec3::new(0., 20., 0.),
                DVec3::Y,
                64,
                64,
            )
            .unwrap();
            let target = attachment(
                &r.device,
                64,
                64,
                r.format(),
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            );

            // This must succeed without throwing "4096 object slots exceeded"
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &draws,
                None,
            )
            .unwrap();

            assert!(r.paged_uniforms.total_capacity() >= 5000);
            assert!(r.paged_uniforms.pages.len() >= 3);

            let summary = r.stats_summary().unwrap();
            assert_eq!(summary.last_frame.object_count, 5000);
            assert!(summary.last_frame.uniform_pages >= 3);
        });
    }

    #[test]
    #[ignore = "requires a native GPU or Mesa Vulkan software adapter"]
    fn device_lost_and_state_recovery_cycle() {
        pollster::block_on(async {
            let inst = instance();
            let (_, device, queue) = device(&inst, None).await.unwrap();
            let mut r =
                Renderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb, 64, 64).unwrap();
            assert!(r.check_health().is_ok());
            assert_eq!(*r.device_status(), DeviceStatus::Running);

            // Simulate explicit device lost
            r.mark_device_lost("SyntheticLost", "Test injected loss");
            assert!(!r.check_health().is_ok());
            assert!(matches!(r.device_status(), DeviceStatus::Lost { .. }));

            // Transition: start recreating
            r.device_context.start_recreating();
            assert!(matches!(r.device_status(), DeviceStatus::Recreating));

            // Transition: advance to rehydrating
            r.device_context.advance_to_rehydrating();
            assert!(matches!(r.device_status(), DeviceStatus::Rehydrating));

            // Complete recovery
            r.device_context.complete_recovery();
            assert_eq!(*r.device_status(), DeviceStatus::Running);
            assert!(r.check_health().is_ok());
        });
    }

    #[test]
    #[ignore = "requires a native GPU or Mesa Vulkan software adapter"]
    fn stats_metrics_and_batch_upload_verification() {
        pollster::block_on(async {
            let inst = instance();
            let (_, device, queue) = device(&inst, None).await.unwrap();
            let mut r =
                Renderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb, 64, 64).unwrap();
            let mut p = cesium_formats::decode_content(
                include_bytes!("../../../tests/fixtures/triangle.glb"),
                &Default::default(),
            )
            .unwrap()
            .primitives
            .remove(0);
            p.material.unlit = true;
            let mesh = r.upload(&p, DMat4::IDENTITY, false).unwrap();

            let camera = MathCamera::look_at(
                DVec3::new(0., 20., 100.),
                DVec3::new(0., 20., 0.),
                DVec3::Y,
                64,
                64,
            )
            .unwrap();
            let target = attachment(
                &r.device,
                64,
                64,
                r.format(),
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            );

            let draws = vec![&mesh; 100];
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &draws,
                None,
            )
            .unwrap();

            let summary = r
                .stats_summary()
                .expect("summary should be available after render");
            assert_eq!(summary.sample_count, 1);
            assert_eq!(summary.last_frame.draw_calls, 100);
            assert_eq!(summary.last_frame.object_count, 100);
            assert_eq!(summary.last_frame.triangles_drawn, 100); // 1 triangle per mesh * 100
            assert!(summary.last_frame.total_cpu_duration.as_nanos() > 0);
            assert!(summary.last_frame.uniform_upload_duration.as_nanos() > 0);
            assert!(summary.last_frame.pass_encode_duration.as_nanos() > 0);
        });
    }

    #[test]
    #[ignore = "requires a native GPU or Mesa Vulkan software adapter"]
    fn point_list_render_and_pick() {
        pollster::block_on(async {
            let inst = instance();
            let (_, device, queue) = device(&inst, None).await.unwrap();
            let mut r =
                Renderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb, 64, 64).unwrap();
            let mut p = cesium_formats::decode_content(
                include_bytes!("../../../tests/fixtures/triangle.glb"),
                &Default::default(),
            )
            .unwrap()
            .primitives
            .remove(0);
            p.vertices.truncate(1);
            p.vertices[0].position = [0., 20., 0.];
            p.vertices[0].feature_id = 7;
            p.vertices[0].color = [0., 1., 0., 1.];
            p.indices = vec![0];
            p.material = cesium_formats::Material {
                unlit: true,
                ..Default::default()
            };
            let mut point = r.upload_points(&p, DMat4::IDENTITY, true).unwrap();
            let camera = MathCamera::look_at(
                DVec3::new(0., 20., 100.),
                DVec3::new(0., 20., 0.),
                DVec3::Y,
                64,
                64,
            )
            .unwrap();
            let target = attachment(
                &r.device,
                64,
                64,
                r.format(),
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            );
            let mut picked = None;
            for x in [31, 32] {
                for y in [31, 32] {
                    r.render(
                        &target.create_view(&Default::default()),
                        camera,
                        &[&point],
                        Some((x, y)),
                    )
                    .unwrap();
                    wait(&r);
                    if let Some(f) = r.poll_pick().unwrap() {
                        assert_eq!((f.mesh, f.feature), (point.id, 7));
                        picked = Some((x, y));
                    }
                }
            }
            let (x, y) = picked.expect("point was not rasterized or pickable");
            assert_eq!(pixel_at(&r, &target, x, y), [0, 255, 0, 255]);
            Renderer::configure_points(
                &mut point,
                PointStyle {
                    size: 9.0,
                    ..Default::default()
                },
            )
            .unwrap();
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&point],
                Some((x + 3, y)),
            )
            .unwrap();
            wait(&r);
            assert_eq!(r.poll_pick().unwrap().unwrap().feature, 7);
            assert_eq!(pixel_at(&r, &target, x + 3, y), [0, 255, 0, 255]);
            assert_ne!(pixel_at(&r, &target, x + 6, y), [0, 255, 0, 255]);
            Renderer::configure_points(
                &mut point,
                PointStyle {
                    geometric_error: Some(16.0),
                    maximum_attenuation: 16.0,
                    ..Default::default()
                },
            )
            .unwrap();
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&point],
                Some((x + 3, y)),
            )
            .unwrap();
            wait(&r);
            assert!(r.poll_pick().unwrap().is_some(), "near attenuated point");
            let far_camera = MathCamera::look_at(
                DVec3::new(0., 20., 200.),
                DVec3::new(0., 20., 0.),
                DVec3::Y,
                64,
                64,
            )
            .unwrap();
            r.render(
                &target.create_view(&Default::default()),
                far_camera,
                &[&point],
                Some((x + 3, y)),
            )
            .unwrap();
            wait(&r);
            assert!(r.poll_pick().unwrap().is_none(), "far point should shrink");
            assert!(Renderer::configure_points(
                &mut point,
                PointStyle {
                    size: f32::NAN,
                    ..Default::default()
                }
            )
            .is_err());
            p.indices = vec![3];
            assert!(r.upload_points(&p, DMat4::IDENTITY, true).is_err());
            p.vertices.push(p.vertices[0]);
            p.vertices[1].feature_id = 9;
            p.vertices[0].position = [1000., 20., 0.];
            p.indices = vec![1];
            let reordered = r.upload_points(&p, DMat4::IDENTITY, true).unwrap();
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&reordered],
                Some((x, y)),
            )
            .unwrap();
            wait(&r);
            assert_eq!(r.poll_pick().unwrap().unwrap().feature, 9);
            p.vertices.truncate(1);
            p.vertices[0].position = [0., 20., 0.];
            p.indices = vec![0];
            p.material.lambert = true;
            p.vertices[0].normal = (-DVec3::new(1.0, 0.5, 0.8).normalize())
                .as_vec3()
                .to_array();
            let mut shaded = r.upload_points(&p, DMat4::IDENTITY, true).unwrap();
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&shaded],
                None,
            )
            .unwrap();
            wait(&r);
            let color = pixel_at(&r, &target, x, y);
            assert!(
                (168..=171).contains(&color[1]),
                "ambient Lambert color: {color:?}"
            );
            Renderer::configure_points(
                &mut shaded,
                PointStyle {
                    normal_shading: false,
                    ..Default::default()
                },
            )
            .unwrap();
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&shaded],
                Some((x, y)),
            )
            .unwrap();
            wait(&r);
            assert!(r.poll_pick().unwrap().is_some());
            assert_eq!(pixel_at(&r, &target, x, y), [0, 255, 0, 255]);
            Renderer::configure_points(
                &mut shaded,
                PointStyle {
                    normal_shading: false,
                    back_face_culling: true,
                    ..Default::default()
                },
            )
            .unwrap();
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&shaded],
                Some((x, y)),
            )
            .unwrap();
            wait(&r);
            assert!(
                r.poll_pick().unwrap().is_none(),
                "back-facing point must not be picked"
            );
            assert_ne!(pixel_at(&r, &target, x, y), [0, 255, 0, 255]);
            let opposite = MathCamera::look_at(
                DVec3::new(0., 20., -100.),
                DVec3::new(0., 20., 0.),
                DVec3::Y,
                64,
                64,
            )
            .unwrap();
            r.render(
                &target.create_view(&Default::default()),
                opposite,
                &[&shaded],
                Some((x, y)),
            )
            .unwrap();
            wait(&r);
            assert_eq!(r.poll_pick().unwrap().unwrap().feature, 7);
            assert_eq!(pixel_at(&r, &target, x, y), [0, 255, 0, 255]);
            p.material.lambert = false;
            let mut without_normals = r.upload_points(&p, DMat4::IDENTITY, true).unwrap();
            Renderer::configure_points(
                &mut without_normals,
                PointStyle {
                    back_face_culling: true,
                    ..Default::default()
                },
            )
            .unwrap();
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&without_normals],
                Some((x, y)),
            )
            .unwrap();
            wait(&r);
            assert_eq!(
                r.poll_pick().unwrap().unwrap().feature,
                7,
                "no normals means no back-face culling"
            );
            let projection = camera.projection().unwrap();
            p.vertices[0].position = [(100.0 / projection.x_axis.x) * 1.03, 20.0, 0.0];
            let mut outside = r.upload_points(&p, DMat4::IDENTITY, true).unwrap();
            Renderer::configure_points(
                &mut outside,
                PointStyle {
                    size: 9.0,
                    ..Default::default()
                },
            )
            .unwrap();
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&outside],
                Some((63, y)),
            )
            .unwrap();
            wait(&r);
            assert!(
                r.poll_pick().unwrap().is_none(),
                "point center outside frustum is clipped"
            );
            p.vertices[0].position[0] = (100.0 / projection.x_axis.x) * 0.98;
            let mut inside = r.upload_points(&p, DMat4::IDENTITY, true).unwrap();
            Renderer::configure_points(
                &mut inside,
                PointStyle {
                    size: 9.0,
                    ..Default::default()
                },
            )
            .unwrap();
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&inside],
                Some((63, y)),
            )
            .unwrap();
            wait(&r);
            assert_eq!(
                r.poll_pick().unwrap().unwrap().feature,
                7,
                "inside point extends to viewport edge"
            );
            assert_eq!(r.stats_summary().unwrap().last_frame.triangles_drawn, 0);
        });
    }

    #[test]
    #[ignore = "requires a native GPU or Mesa Vulkan software adapter"]
    fn one_pixel_lines_pick_and_occlusion() {
        pollster::block_on(async {
            let inst = instance();
            let (_, device, queue) = device(&inst, None).await.unwrap();
            let mut r =
                Renderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb, 64, 64).unwrap();
            let mut p = cesium_formats::decode_content(
                include_bytes!("../../../tests/fixtures/triangle.glb"),
                &Default::default(),
            )
            .unwrap()
            .primitives
            .remove(0);
            p.material.unlit = true;
            p.material.base_color = [0., 1., 0., 1.];
            p.vertices.truncate(2);
            p.vertices[0].position = [-40., 20., 0.];
            p.vertices[1].position = [40., 20., 0.];
            p.indices = vec![0, 1];
            let line = r.upload_lines(&p, DMat4::IDENTITY, true).unwrap();
            assert!(line.line);
            let camera = MathCamera::look_at(
                DVec3::new(0., 20., 100.),
                DVec3::new(0., 20., 0.),
                DVec3::Y,
                64,
                64,
            )
            .unwrap();
            let target = attachment(
                &r.device,
                64,
                64,
                r.format(),
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            );
            let draw = |r: &mut Renderer, meshes: &[&GpuMesh], y| {
                r.render(
                    &target.create_view(&Default::default()),
                    camera,
                    meshes,
                    Some((32, y)),
                )
                .unwrap();
                wait(r);
                r.poll_pick().unwrap()
            };
            assert!([31, 32]
                .into_iter()
                .any(|y| draw(&mut r, &[&line], y).is_some_and(|f| f.mesh == line.id)));
            let mut p = cesium_formats::decode_content(
                include_bytes!("../../../tests/fixtures/triangle.glb"),
                &Default::default(),
            )
            .unwrap()
            .primitives
            .remove(0);
            p.material.unlit = true;
            p.material.base_color = [1., 0., 0., 1.];
            let front = r
                .upload(&p, DMat4::from_translation(DVec3::new(0., 0., 20.)), true)
                .unwrap();
            for meshes in [[&line, &front], [&front, &line]] {
                assert_eq!(draw(&mut r, &meshes, 32).unwrap().mesh, front.id);
                assert_eq!(pixel(&r, &target), [255, 0, 0, 255]);
            }
        });
    }

    #[test]
    #[ignore = "requires a native GPU or Mesa Vulkan software adapter"]
    fn transparent_order_and_procedural_alpha_pick() {
        pollster::block_on(async {
            let inst = instance();
            let (_, device, queue) = device(&inst, None).await.unwrap();
            let mut r =
                Renderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb, 64, 64).unwrap();
            let mut p = cesium_formats::decode_content(
                include_bytes!("../../../tests/fixtures/triangle.glb"),
                &Default::default(),
            )
            .unwrap()
            .primitives
            .remove(0);
            p.material.unlit = true;
            p.material.double_sided = true;
            let camera = MathCamera::look_at(
                DVec3::new(0., 20., 100.),
                DVec3::new(0., 20., 0.),
                DVec3::Y,
                64,
                64,
            )
            .unwrap();
            let target = attachment(
                &r.device,
                64,
                64,
                r.format(),
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            );
            let draw = |r: &mut Renderer, meshes: &[&GpuMesh]| {
                r.render(
                    &target.create_view(&Default::default()),
                    camera,
                    meshes,
                    Some((32, 32)),
                )
                .unwrap();
                wait(r);
                (pixel(r, &target), r.poll_pick().unwrap())
            };
            p.material.base_color = [0., 0., 1., 1.];
            let back = r
                .upload(&p, DMat4::from_translation(DVec3::new(0., 0., -20.)), true)
                .unwrap();
            p.material.alpha_blend = true;
            p.material.base_color = [1., 0., 0., 0.5];
            let middle = r.upload(&p, DMat4::IDENTITY, true).unwrap();
            p.material.base_color = [0., 1., 0., 0.5];
            let front = r
                .upload(&p, DMat4::from_translation(DVec3::new(0., 0., 20.)), true)
                .unwrap();
            let (color, pick) = draw(&mut r, &[&front, &back, &middle]);
            assert_eq!(pick.unwrap().mesh, front.id);
            for (actual, expected) in color[..3].iter().zip([137i16, 188, 137]) {
                assert!(
                    (*actual as i16 - expected).abs() < 3,
                    "linear alpha blend must match expected RGB"
                );
            }
            assert_eq!(
                draw(&mut r, &[&middle, &front, &back]).0,
                color,
                "input order must not change nonintersecting transparent composition"
            );
            p.material.base_color = [1., 1., 1., 0.];
            let invisible = r
                .upload(&p, DMat4::from_translation(DVec3::new(0., 0., 40.)), true)
                .unwrap();
            let (same, pick) = draw(&mut r, &[&invisible, &middle, &back, &front]);
            assert_eq!(same, color);
            assert_eq!(pick.unwrap().mesh, front.id);
            p.material.alpha_blend = false;
            p.material.base_color = [1.; 4];
            let occluder = r
                .upload(&p, DMat4::from_translation(DVec3::new(0., 0., 50.)), true)
                .unwrap();
            let (c, pick) = draw(&mut r, &[&front, &middle, &back, &occluder]);
            assert_eq!(c, [255; 4]);
            assert_eq!(pick.unwrap().mesh, occluder.id);
            p.material.alpha_blend = true;
            p.material.base_color = [1., 0., 0., 0.];
            let render_pattern = |r: &mut Renderer, p: &cesium_formats::Primitive| {
                let m = r.upload(p, DMat4::IDENTITY, true).unwrap();
                let (c, pick) = draw(r, &[&m, &back]);
                (c, pick.unwrap().mesh == m.id)
            };
            p.material.pattern = Some(cesium_formats::Pattern {
                kind: 1,
                secondary: [0., 1., 0., 1.],
                repeat: [4., 4.],
                offset: 0.,
                axis: 0,
                thickness: [1.; 2],
                cell_alpha: 0.,
            });
            for v in &mut p.vertices {
                v.uv = [0.1, 0.1];
            }
            assert!(!render_pattern(&mut r, &p).1);
            for v in &mut p.vertices {
                v.uv = [0.1, 0.8];
            }
            let (c, hit) = render_pattern(&mut r, &p);
            assert!(hit && c[1] > 250 && c[0] < 5);
            p.material.pattern.as_mut().unwrap().kind = 2;
            p.material.pattern.as_mut().unwrap().repeat = [2.; 2];
            for v in &mut p.vertices {
                v.uv = [0.1, 0.1];
            }
            assert!(!render_pattern(&mut r, &p).1);
            for v in &mut p.vertices {
                v.uv = [0.6, 0.1];
            }
            assert!(render_pattern(&mut r, &p).1);
            p.material.base_color = [0., 1., 0., 1.];
            p.material.pattern.as_mut().unwrap().kind = 3;
            for v in &mut p.vertices {
                v.uv = [0.25, 0.25];
            }
            assert!(!render_pattern(&mut r, &p).1);
            for v in &mut p.vertices {
                v.uv = [0.5, 0.5];
            }
            assert!(render_pattern(&mut r, &p).1);
            p.material.pattern.as_mut().unwrap().thickness = [0.; 2];
            assert!(!render_pattern(&mut r, &p).1);
            p.material.pattern.as_mut().unwrap().kind = 6;
            p.material.base_color = [1., 1., 0., 1.];
            p.material.pattern.as_mut().unwrap().secondary = [0., 1., 1., 0.];
            for v in &mut p.vertices {
                v.uv = [0.25, 0.25];
            }
            let (dot, hit) = render_pattern(&mut r, &p);
            assert!(hit && dot[0] > 250 && dot[1] > 250 && dot[2] < 5);
            for v in &mut p.vertices {
                v.uv = [0., 0.];
            }
            assert!(
                !render_pattern(&mut r, &p).1,
                "transparent Dot background must pick through"
            );
        });
    }

    #[test]
    #[ignore = "requires a native GPU or Mesa Vulkan software adapter"]
    fn textured_material_channels_and_alpha_pick() {
        pollster::block_on(async {
            let inst = instance();
            let (_, device, queue) = device(&inst, None).await.unwrap();
            let mut r =
                Renderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb, 64, 64).unwrap();
            let content = cesium_formats::decode_content(
                include_bytes!("../../../tests/fixtures/textured.glb"),
                &Default::default(),
            )
            .unwrap();
            let mut p = content.primitives[0].clone();
            let camera = MathCamera::look_at(
                DVec3::new(0.0, 20.0, 100.0),
                DVec3::new(0.0, 20.0, 0.0),
                DVec3::Y,
                64,
                64,
            )
            .unwrap();
            let target = attachment(
                &r.device,
                64,
                64,
                r.format(),
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            );
            let render = |r: &mut Renderer, p: &cesium_formats::Primitive| {
                let mesh = r.upload(p, DMat4::IDENTITY, true).unwrap();
                assert_eq!(mesh.bytes, p.gpu_bytes());
                r.render(
                    &target.create_view(&Default::default()),
                    camera,
                    &[&mesh],
                    Some((32, 32)),
                )
                .unwrap();
                wait(r);
                let hit = r.poll_pick().unwrap().is_some();
                (pixel(r, &target), hit)
            };
            let image = |rgba: [u8; 4]| {
                std::sync::Arc::new(cesium_formats::TextureImage {
                    width: 1,
                    height: 1,
                    rgba: rgba.to_vec(),
                 compressed: None })
            };
            let (green, hit) = render(&mut r, &p);
            assert!(hit && green[1] > green[0] && green[1] > green[2]);
            p.material.textures[3].as_mut().unwrap().image = image([0, 0, 0, 255]);
            let (occluded, _) = render(&mut r, &p);
            assert_ne!(green, occluded);
            p.material.textures[2].as_mut().unwrap().image = image([255, 128, 128, 255]);
            let (normal, _) = render(&mut r, &p);
            assert_ne!(occluded, normal);
            p.material.textures[1].as_mut().unwrap().image = image([0, 80, 255, 255]);
            let (metal, _) = render(&mut r, &p);
            assert_ne!(normal, metal);
            p.material.emissive = [0.0, 0.0, 1.0];
            p.material.textures[4].as_mut().unwrap().image = image([0, 0, 255, 255]);
            let (emissive, _) = render(&mut r, &p);
            assert!(emissive[2] > metal[2] + 30);
            p.material.textures[0].as_mut().unwrap().image = image([255, 255, 255, 0]);
            let (_, hit) = render(&mut r, &p);
            assert!(!hit); // Alpha from the texture is shared by color and ID passes.
            p.material.alpha_mask = None;
            let (_, hit) = render(&mut r, &p);
            assert!(hit); // OPAQUE ignores texture alpha.
            let mut uv = content.primitives[0].clone();
            for vertex in &mut uv.vertices {
                vertex.uv = [0.25, 0.25];
                vertex.uv1 = [0.75, 0.25];
            }
            uv.material.textures[0].as_mut().unwrap().image =
                std::sync::Arc::new(cesium_formats::TextureImage {
                    width: 2,
                    height: 2,
                    rgba: vec![
                        255, 0, 0, 255, 0, 255, 0, 255, 255, 0, 0, 255, 255, 0, 0, 255,
                    ],
                 compressed: None });
            let (uv1, _) = render(&mut r, &uv);
            assert!(uv1[1] > uv1[0]);
            uv.material.textures[0].as_mut().unwrap().tex_coord = 0;
            let (uv0, _) = render(&mut r, &uv);
            assert!(uv0[0] > uv0[1]);
            for vertex in &mut uv.vertices {
                vertex.color = [0.1, 1.0, 1.0, 1.0];
            }
            let (tinted, _) = render(&mut r, &uv);
            assert!(tinted[0] < uv0[0]);
            r.resize(64, 64).unwrap();
        });
    }

    #[test]
    #[ignore = "requires a native GPU or Mesa Vulkan software adapter"]
    fn offscreen_render_and_pick() {
        pollster::block_on(async {
            let instance = instance();
            let (_, device, queue) = device(&instance, None).await.unwrap();
            let mut r =
                Renderer::new(device, queue, wgpu::TextureFormat::Rgba8UnormSrgb, 64, 64).unwrap();
            let c = cesium_formats::decode_content(
                include_bytes!("../../../tests/fixtures/triangle.glb"),
                &Default::default(),
            )
            .unwrap();
            let mesh = r.upload(&c.primitives[0], DMat4::IDENTITY, true).unwrap();
            let camera = MathCamera::look_at(
                DVec3::new(0.0, 20.0, 100.0),
                DVec3::new(0.0, 20.0, 0.0),
                DVec3::Y,
                64,
                64,
            )
            .unwrap();
            let target = attachment(
                &r.device,
                64,
                64,
                r.format(),
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            );
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&mesh],
                Some((32, 32)),
            )
            .unwrap();
            r.device
                .poll(wgpu::PollType::Wait {
                    submission_index: None,
                    timeout: Some(std::time::Duration::from_secs(30)),
                })
                .unwrap();
            assert_eq!(
                r.poll_pick(),
                Some(Some(FeatureRef {
                    mesh: mesh.id,
                    feature: 0
                }))
            );
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&mesh],
                Some((0, 0)),
            )
            .unwrap();
            r.device
                .poll(wgpu::PollType::Wait {
                    submission_index: None,
                    timeout: Some(std::time::Duration::from_secs(30)),
                })
                .unwrap();
            assert_eq!(r.poll_pick(), Some(None));
            let orange = pixel(&r, &target);
            assert!(orange[0] > orange[1] && orange[1] > orange[2]);
            r.selected = Some(FeatureRef {
                mesh: mesh.id,
                feature: 0,
            });
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&mesh],
                None,
            )
            .unwrap();
            let highlighted = pixel(&r, &target);
            assert_ne!(orange, highlighted);
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&mesh],
                Some((32, 32)),
            )
            .unwrap();
            r.resize(64, 64).unwrap();
            wait(&r);
            assert_eq!(r.poll_pick(), Some(None));
            let mut masked = c.primitives[0].clone();
            masked.material.alpha_mask = Some(0.5);
            masked.material.base_color[3] = 0.1;
            let masked = r.upload(&masked, DMat4::IDENTITY, true).unwrap();
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&masked],
                Some((32, 32)),
            )
            .unwrap();
            wait(&r);
            assert_eq!(r.poll_pick(), Some(None));
            let mut single = c.primitives[0].clone();
            single.material.double_sided = false;
            let reflected = r
                .upload(&single, DMat4::from_scale(DVec3::new(-1.0, 1.0, 1.0)), true)
                .unwrap();
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&reflected],
                Some((32, 32)),
            )
            .unwrap();
            wait(&r);
            assert_eq!(
                r.poll_pick(),
                Some(Some(FeatureRef {
                    mesh: reflected.id,
                    feature: 0
                }))
            );
            r.resize(0, 0).unwrap();
            r.render(
                &target.create_view(&Default::default()),
                camera,
                &[&mesh],
                None,
            )
            .unwrap();
        });
    }
}
