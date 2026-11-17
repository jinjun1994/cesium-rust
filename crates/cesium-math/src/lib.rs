//! Column vectors, metres, radians, right-handed ECEF and negative-Z eye space.
use glam::{DMat3, DMat4, DVec3, Mat4, Vec4};
use thiserror::Error;
mod add_all_to_array;
mod append_forward_slash;
mod approximate_terrain_heights;
mod array_remove_duplicates;
pub mod articulation_stage_type;
mod associative_array;
mod attribute_compression;
mod attribute_type;
mod axis_aligned_bounding_box;
mod barycentric_coordinates;
mod binary_search;
mod billboard_collection;
mod billboard_graphics;
mod billboard_visualizer;
mod bounding_rectangle;
mod bounding_sphere_state;
mod box_geometry;
mod box_geometry_updater;
mod box_graphics;
mod build_module_url;
mod cartesian;
mod cartographic_geocoder_service;
mod credit;
mod bing_maps_geocoder_service;
mod google_geocoder_service;
mod open_cage_geocoder_service;
mod pelias_geocoder_service;
mod ion_geocoder_service;
mod vr_the_world_terrain_provider;
mod trusted_servers;
mod itwin_platform;
mod snap_service;
mod ion_snap_service;
mod video_synchronizer;
mod catmull_rom_spline;
mod celestial_frame_transforms;
mod check;
mod circle_geometry;
mod classification_type;
mod clipping_plane_collection;
mod clone_util;
mod clock;
mod color;
mod color_geometry_instance_attribute;
mod color_blend_mode;
mod combine;
mod constant_spline;
mod coplanar_polygon_geometry;
mod core_math;
mod corridor_geometry;
mod corridor_geometry_library;
mod corridor_geometry_updater;
mod corridor_graphics;
mod ground_polyline_geometry;
mod create_guid;
mod custom_shader;
mod culling_volume;
mod cylinder_geometry;
mod cylinder_geometry_updater;
mod cylinder_graphics;
mod data_source_clock;
mod custom_data_source;
mod czml_data_source;
mod export_kml;
mod geo_json_data_source;
mod gpx_data_source;
mod kml_data_source;
mod xml;
mod data_source_collection;
mod data_source_display;
mod defined;
mod distance_display_condition;
mod distance_display_condition_geometry_instance_attribute;
mod double_ended_priority_queue;
mod doubly_linked_list;
mod earth_orientation_parameters;
mod ellipsoid;
mod ellipsoid_geodesic;
mod ellipsoid_geometry;
mod ellipsoid_geometry_updater;
mod ellipsoid_graphics;
mod ellipsoid_rhumb_line;
mod ellipsoid_tangent_plane;
mod ellipsoidal_occluder;
mod ellipse_geometry;
mod ellipse_geometry_updater;
mod ellipse_graphics;
mod encoded_cartesian;
mod errors;
mod event;
mod feature_detection;
mod fixed_frame_transforms;
mod fullscreen;
mod frustum;
mod frustum_geometry;
mod geometry;
mod geometry_pipeline;
mod dynamic_geometry_updater;
mod easing_function;
mod geometry_updater;
mod geometry_updater_set;
mod ground_geometry_updater;
mod heap;
mod heightmap_terrain_data;
mod hermite_polynomial_approximation;
mod hermite_spline;
mod hilbert_order;
mod iau2000_orientation;
mod iau_2006_xys_data;
mod iau_orientation_axes;
mod index_datatype;
mod intersections;
mod intersections_2d;
mod is_leap_year;
mod julian_date;
mod kml_tour;
mod label_collection;
mod label_graphics;
mod label_style;
mod label_visualizer;
mod lagrange_polynomial_approximation;
mod linear_approximation;
mod linear_spline;
mod managed_array;
mod material_property;
mod matrices;
mod merge_sort;
mod morton_order;
mod model_graphics;
mod occluder;
mod origin;
mod path_graphics;
mod path_mode;
mod oriented_bounding_box;
mod plane;
mod plane_geometry;
mod plane_geometry_updater;
mod plane_graphics;
mod point_graphics;
mod point_primitive_collection;
mod point_visualizer;
mod model_visualizer;
mod path_visualizer;
mod polyline_visualizer;
mod geometry_visualizer;
mod cesium_3dtileset_visualizer;
mod property;
mod property_bag;
mod reference_frame;
mod sampled_property;
mod split_direction;
mod node_transformation_property;
mod velocity_properties;
mod pixel_format;
mod pin_builder;
mod point_inside_triangle;
mod polygon_geometry;
mod polygon_geometry_library;
mod polygon_geometry_updater;
mod polygon_graphics;
mod polygon_outline_geometry;
mod polygon_pipeline;
mod polynomial;
mod polyline_geometry;
mod polyline_geometry_updater;
mod polyline_graphics;
mod polyline_pipeline;
mod polyline_volume_geometry;
mod polyline_volume_geometry_library;
mod polyline_volume_geometry_updater;
mod polyline_volume_graphics;
mod polyline_volume_outline_geometry;
mod projection;
mod quantized_mesh_terrain_data;
mod quaternion;
mod quaternion_spline;
mod queue;
mod ray;
mod rectangle;
mod reference_property;
mod rectangle_geometry;
mod rectangle_geometry_library;
mod rectangle_geometry_updater;
mod static_geometry_color_batch;
mod static_geometry_per_material_batch;
mod static_ground_geometry_color_batch;
mod static_ground_geometry_per_material_batch;
mod static_ground_polyline_per_material_batch;
mod static_outline_geometry_batch;
mod rectangle_outline_geometry;
mod rectangle_graphics;
mod rectangle_collision_checker;
mod request;
mod request_error_event;
mod request_scheduler;
mod s2_cell;
mod scalar;
mod scene_mode;
mod show_geometry_instance_attribute;
mod shadow_mode;
mod simple_polyline_geometry;
mod simon1994_planetary_positions;
mod spline;
mod spline_common;
mod srgb_to_linear;
mod stepped_spline;
mod sphere;
mod sphere_geometry;
mod spherical;
mod stereographic;
mod subdivide_array;
mod terrain_encoding;
mod terrain_offset_property;
mod arcgis_terrain_provider;
mod cesium_3d_tiles_terrain_data;
mod cesium_3d_tiles_terrain_provider;
mod google_earth_enterprise_metadata;
mod google_earth_enterprise_terrain_data;
mod google_earth_enterprise_terrain_provider;
mod cesium_terrain_provider;
mod cesium_3dtileset_graphics;
mod create_material_property_descriptor;
mod create_world_bathymetry_async;
mod create_world_terrain_async;
mod resize_image_to_next_power_of_two;
mod sample_terrain;
mod screen_space_event_handler;
mod task_processor;
mod write_text_to_canvas;
mod image_from_typed_array;
mod ktx2_transcoder;
mod default_proxy;
mod resource;
mod ion;
mod ion_resource;
mod iso8601;
mod entity_collection;
mod composite_entity_collection;
mod terrain_mesh;
mod terrain_picker;
mod terrain_provider;
mod time_constants;
mod time_interval;
mod time_interval_collection;
mod tile_availability;
mod tiling;
mod tipsify;
mod tracking_reference_frame;
mod entity;
mod entity_cluster;
mod entity_view;
mod tridiagonal_system_solver;
mod translation_rotation_scale;
mod typed_array_helpers;
mod uri_helpers;
mod visualizer;
mod vertex_format;
mod vertical_exaggeration;
mod vector_provider;
mod wall_geometry;
mod wall_geometry_updater;
mod wall_graphics;
mod warnings;
mod winding_order;
mod wireframe_index_generator;
pub use add_all_to_array::add_all_to_array;
pub use append_forward_slash::append_forward_slash;
pub use approximate_terrain_heights::{ApproximateTerrainHeights, TerrainHeights, TileXYLevel};
pub use array_remove_duplicates::array_remove_duplicates;
pub use articulation_stage_type::ArticulationStageType;
pub use associative_array::AssociativeArray;
pub use attribute_compression::AttributeCompression;
pub use attribute_type::AttributeType;
pub use axis_aligned_bounding_box::AxisAlignedBoundingBox;
pub use barycentric_coordinates::{
    barycentric_coordinates, barycentric_coordinates_2d, BarycentricCoordinates,
};
pub use binary_search::{binary_search, binary_search_cesium};
pub use billboard_collection::{Billboard, BillboardCollection};
pub use billboard_graphics::{
    BillboardGraphics, BillboardGraphicsOptions, BillboardGraphicsValues,
};
pub use billboard_visualizer::BillboardVisualizer;
pub use bounding_rectangle::BoundingRectangle;
pub use bounding_sphere_state::BoundingSphereState;
pub use box_geometry::{BoxGeometry, BoxOutlineGeometry};
pub use box_geometry_updater::{
    BoxFillGeometryInstance, BoxGeometryOptions, BoxGeometryUpdater, BoxOutlineGeometryInstance,
    DynamicBoxGeometryUpdater,
};
pub use box_graphics::{BoxGraphics, BoxGraphicsOptions, BoxGraphicsValues};
pub use classification_type::ClassificationType;
pub use clipping_plane_collection::ClippingPlaneCollection;
pub use color_blend_mode::ColorBlendMode;
pub use custom_shader::CustomShader;
pub use cesium_3dtileset_graphics::{
    Cesium3DTilesetGraphics, Cesium3DTilesetGraphicsOptions, Cesium3DTilesetGraphicsValues,
};
pub use corridor_graphics::{
    CorridorGraphics, CorridorGraphicsOptions, CorridorGraphicsValues,
};
pub use cylinder_graphics::{
    CylinderGraphics, CylinderGraphicsOptions, CylinderGraphicsValues,
};
pub use data_source_clock::DataSourceClock;
pub use custom_data_source::CustomDataSource;
pub use czml_data_source::{CzmlDataSource, CzmlLoadOptions};
pub use export_kml::{export_kml, ExportKmlOptions, ExportKmlResult};
pub use gpx_data_source::{
    GpxBounds, GpxCopyright, GpxDataSource, GpxLink, GpxLoadOptions, GpxMetadata, GpxPerson,
};
pub use kml_data_source::{KmlDataSource, KmlLoadOptions};
pub use geo_json_data_source::{
    CrsLinkHandlerFn, CrsTransformFn, DescribeFeatureFn, GeoJsonDataSource, GeoJsonDefaults,
    GeoJsonLoadOptions,
};
pub use data_source_collection::DataSourceCollection;
pub use data_source_display::{
    DataSourceDisplay, DataSourceDisplayOptions, DataSourceDisplayScene,
    DisplayPrimitiveCollection, VisualizersCallback,
};
pub use ellipse_graphics::{EllipseGraphics, EllipseGraphicsOptions, EllipseGraphicsValues};
pub use ellipsoid_graphics::{
    EllipsoidGraphics, EllipsoidGraphicsOptions, EllipsoidGraphicsValues,
};
pub use build_module_url::{
    build_module_url, build_module_url_from_base_url, clear_base_url, get_base_url,
    match_cesium_script_url, set_base_url,
};
pub use cartesian::{Cartesian2, Cartesian3, Cartesian4};
pub use cartographic_geocoder_service::{CartographicGeocoderService, GeocoderResult};
pub use credit::Credit;
pub use bing_maps_geocoder_service::{
    BingMapsGeocoderResult, BingMapsGeocoderService, BingMapsGeocoderServiceOptions,
};
pub use google_geocoder_service::{
    GoogleGeocoderAttribution, GoogleGeocoderResult, GoogleGeocoderService,
    GoogleGeocoderServiceOptions,
};
pub use open_cage_geocoder_service::{
    GeocoderDestination, OpenCageGeocoderResult, OpenCageGeocoderService,
};
pub use pelias_geocoder_service::{
    GeocodeType, PeliasAttribution, PeliasGeocoderResult, PeliasGeocoderService,
};
pub use ion_geocoder_service::{
    IonGeocodeProviderType, IonGeocoderService, IonGeocoderServiceOptions,
    DEFAULT_ION_ACCESS_TOKEN, DEFAULT_ION_SERVER,
};
pub use vr_the_world_terrain_provider::{
    VRTheWorldDataRectangle, VRTheWorldTerrainProvider, VRTheWorldTerrainProviderOptions,
};
pub use trusted_servers::TrustedServers;
pub use itwin_platform::{
    ITwinExportStatus, ITwinExportType, ITwinPlatform, ITwinRealityDataType,
    DEFAULT_ITWIN_API_ENDPOINT,
};
pub use snap_service::SnapService;
pub use ion_snap_service::{
    IonSnapGeometryType, IonSnapHeat, IonSnapMode, IonSnapOptions, IonSnapParentGeometryType,
    IonSnapResult, IonSnapService,
};
pub use video_synchronizer::{
    VideoElementMock, VideoSynchronizer, VideoSynchronizerOptions,
};
pub use catmull_rom_spline::CatmullRomSpline;
pub use celestial_frame_transforms::CelestialFrameTransforms;
pub use check::Check;
pub use circle_geometry::{CircleGeometry, CircleOutlineGeometry};
pub use clone_util::clone_value;
pub use clock::{Clock, ClockOptions, ClockRange, ClockStep};
pub use color::Color;
pub use color_geometry_instance_attribute::ColorGeometryInstanceAttribute;
pub use combine::combine;
pub use constant_spline::ConstantSpline;
pub use spline_common::{clamp_time, find_time_interval, find_time_interval_with_start, wrap_time};
pub use coplanar_polygon_geometry::{
    CoplanarPolygonGeometry, CoplanarPolygonOutlineGeometry, PolygonHierarchy,
};
pub use core_math::*;
pub use corridor_geometry::{
    CorridorGeometry, CorridorGeometryOptions, CorridorOutlineGeometry,
    CorridorOutlineGeometryOptions,
};
pub use corridor_geometry_library::{
    CorridorCorner, CorridorGeometryLibrary, CorridorParameters, CorridorPositions,
};
pub use corridor_geometry_updater::{
    CorridorFillGeometryInstance, CorridorGeometryUpdater, CorridorOutlineGeometryInstance,
    CorridorUpdaterOptions, DynamicCorridorGeometryUpdater,
};
pub use ground_polyline_geometry::{
    GroundPolylineGeometry, GroundPolylineGeometryOptions,
};
pub use create_guid::create_guid;
pub use culling_volume::{BoundingVolume, CullingVolume, Intersect};
pub use cylinder_geometry::{CylinderGeometry, CylinderOutlineGeometry};
pub use cylinder_geometry_updater::{
    CylinderFillGeometryInstance, CylinderGeometryOptions, CylinderGeometryUpdater,
    CylinderOutlineGeometryInstance, DynamicCylinderGeometryUpdater,
};
pub use defined::defined;
pub use distance_display_condition::DistanceDisplayCondition;
pub use distance_display_condition_geometry_instance_attribute::DistanceDisplayConditionGeometryInstanceAttribute;
pub use double_ended_priority_queue::DoubleEndedPriorityQueue;
pub use doubly_linked_list::{DoublyLinkedList, DoublyLinkedListNode, NodeId};
pub use earth_orientation_parameters::{
    EarthOrientationParameters, EarthOrientationParametersData, EarthOrientationParametersSample,
};
pub use ellipsoid::Ellipsoid;
pub use ellipsoid_geodesic::EllipsoidGeodesic;
pub use ellipsoid_geometry::{EllipsoidGeometry, EllipsoidOutlineGeometry};
pub use ellipsoid_geometry_updater::{
    DynamicEllipsoidGeometryUpdater, EllipsoidFillGeometryInstance, EllipsoidGeometryOptions,
    EllipsoidGeometryUpdater, EllipsoidOutlineGeometryInstance,
};
pub use ellipsoid_rhumb_line::EllipsoidRhumbLine;
pub use ellipsoid_tangent_plane::EllipsoidTangentPlane;
pub use ellipsoidal_occluder::EllipsoidalOccluder;
pub use ellipse_geometry::{EllipseGeometry, EllipseOutlineGeometry};
pub use ellipse_geometry_updater::{
    DynamicEllipseGeometryUpdater, EllipseFillGeometryInstance, EllipseGeometryOptions,
    EllipseGeometryUpdater, EllipseOutlineGeometryInstance,
};
pub use encoded_cartesian::EncodedCartesian3;
pub use errors::{DeveloperError, RuntimeError};
pub use event::{Event, EventHelper, ListenerId};
pub use feature_detection::{FeatureDetection, UserAgentInfo, WebkitVersion};
pub use fixed_frame_transforms::{FixedFrameTransforms, LocalFrameAxis, LocalFrameToFixedFrameFn};
pub use fullscreen::Fullscreen;
pub use frustum::{
    OrthographicFrustum, OrthographicOffCenterFrustum, PerspectiveFrustum,
    PerspectiveOffCenterFrustum,
};
pub use frustum_geometry::{AnyFrustum, FrustumGeometry, FrustumOutlineGeometry};
pub use hermite_polynomial_approximation::HermitePolynomialApproximation;
pub use hermite_spline::HermiteSpline;
pub use hilbert_order::HilbertOrder;
pub use iau2000_orientation::{Iau2000Orientation, IauOrientationParameters};
pub use iau_2006_xys_data::{Iau2006XysData, Iau2006XysDataOptions, Iau2006XysSample};
pub use iau_orientation_axes::IauOrientationAxes;
pub use geometry::{
    ArcType, ComponentDatatype, CornerType, Geometry, GeometryAttribute, GeometryAttributes,
    GeometryInstance, GeometryInstanceAttribute, GeometryOffsetAttribute, GeometryType,
    PrimitiveType,
};
pub use geometry_pipeline::GeometryPipeline;
pub use dynamic_geometry_updater::DynamicGeometryUpdater;
pub use geometry_updater::{GeometryUpdater, GeometryUpdaterOptions};
pub use geometry_updater_set::{
    CustomUpdater, CustomUpdaterFactory, GeometryUpdaterInstance, GeometryUpdaterSet,
};
pub use ground_geometry_updater::{GroundGeometryUpdater, CLAMP_TO_GROUND};
pub use heap::Heap;
pub use heightmap_terrain_data::{
    CreateMeshOptions, HeightmapBuffer, HeightmapBufferType, HeightmapEncoding, HeightmapStructure,
    HeightmapTerrainData, HeightmapTerrainDataOptions, MAXIMUM_ASYNCHRONOUS_TASKS,
};
pub use index_datatype::{IndexBuffer, IndexDatatype};
pub use intersections::{
    grazing_altitude_location, line_segment_plane, line_segment_sphere, line_segment_triangle,
    ray_axis_aligned_box, ray_plane, ray_sphere, ray_triangle, ray_triangle_parametric,
    triangle_plane_intersection, IntersectionTests, TrianglePlaneIntersection,
};
pub use intersections_2d::Intersections2D;
pub use is_leap_year::is_leap_year;
pub use julian_date::{GregorianDate, JulianDate, LeapSecond, TimeStandard, LEAP_SECONDS};
pub use kml_tour::{
    EasingFunction, KmlCamera, KmlCameraOptions, KmlCameraTarget, KmlLookAt, KmlTour, KmlTourEntry,
    KmlTourFlyTo, KmlTourView, KmlTourWait,
};
pub use label_collection::{Label, LabelCollection};
pub use label_graphics::{LabelGraphics, LabelGraphicsOptions, LabelGraphicsValues};
pub use label_style::LabelStyle;
pub use label_visualizer::LabelVisualizer;
pub use lagrange_polynomial_approximation::LagrangePolynomialApproximation;
pub use linear_approximation::LinearApproximation;
pub use linear_spline::{LinearSpline, SplineInterpolate};
pub use managed_array::ManagedArray;
pub use material_property::{
    CheckerboardMaterialProperty, CheckerboardMaterialValue, ColorMaterialProperty,
    CompositeMaterialProperty, GridMaterialProperty, GridMaterialValue, ImageMaterialProperty,
    ImageMaterialValue, MaterialProperty, MaterialPropertyInterval, MaterialValue,
    PolylineArrowMaterialProperty, PolylineDashMaterialProperty, PolylineDashMaterialValue,
    PolylineGlowMaterialProperty, PolylineGlowMaterialValue, PolylineOutlineMaterialProperty,
    PolylineOutlineMaterialValue, StripeMaterialProperty, StripeMaterialValue, StripeOrientation,
};
pub use matrices::{Matrix2, Matrix3, Matrix4};
pub use merge_sort::merge_sort;
pub use morton_order::MortonOrder;
pub use model_graphics::{ModelGraphics, ModelGraphicsOptions, ModelGraphicsValues};
pub use occluder::{Occluder, Visibility};
pub use origin::{HorizontalOrigin, VerticalOrigin};
pub use path_graphics::{PathGraphics, PathGraphicsOptions, PathGraphicsValues};
pub use path_mode::PathMode;
pub use oriented_bounding_box::OrientedBoundingBox;
pub use plane::Plane;
pub use plane_geometry::{PlaneGeometry, PlaneOutlineGeometry};
pub use plane_geometry_updater::{
    DynamicPlaneGeometryUpdater, PlaneFillGeometryInstance, PlaneGeometryOptions,
    PlaneGeometryUpdater, PlaneOutlineGeometryInstance,
};
pub use plane_graphics::{PlaneGraphics, PlaneGraphicsOptions, PlaneGraphicsValues};
pub use pixel_format::{PixelDatatype, PixelFormat};
pub use pin_builder::{PinBuilder, PinImage};
pub use point_graphics::{PointGraphics, PointGraphicsOptions, PointGraphicsValues};
pub use point_primitive_collection::{
    PointPrimitive, PointPrimitiveCollection, PointPrimitiveOptions,
};
pub use model_visualizer::{
    ModelPrimitive, ModelVisualizer, ModelVisualizerScene,
};
pub use path_visualizer::{
    PathPrimitive, PathVisualizer, PathVisualizerScene,
};
pub use polyline_visualizer::{
    PolylinePrimitive, PolylineVisualizer, PolylineVisualizerScene,
};
pub use point_visualizer::PointVisualizer;
pub use cesium_3dtileset_visualizer::{
    Cesium3DTilesetPrimitive, Cesium3DTilesetVisualizer, TilesetVisualizerScene,
};
pub use geometry_visualizer::{
    GeometryVisualizer, GeometryVisualizerScene, PrimitiveAppearanceType,
    VisualizerGeometryAttributes, VisualizerGeometryPrimitive,
};
pub use visualizer::Visualizer;
pub use point_inside_triangle::{
    point_inside_triangle, point_inside_triangle_2d, point_inside_triangle_3d,
};
pub use polygon_geometry::{
    PolygonGeometry, PolygonGeometryFromPositionsOptions, PolygonGeometryOptions,
};
pub use polygon_geometry_library::PolygonGeometryLibrary;
pub use polygon_geometry_updater::{
    DynamicPolygonGeometryUpdater, PolygonFillGeometryInstance, PolygonGeometryUpdater,
    PolygonOutlineGeometryInstance, PolygonUpdaterOptions,
};
pub use polygon_graphics::{
    PolygonGraphics, PolygonGraphicsOptions, PolygonGraphicsValues,
};
pub use polygon_outline_geometry::{
    PolygonOutlineGeometry, PolygonOutlineGeometryFromPositionsOptions,
    PolygonOutlineGeometryOptions,
};
pub use polygon_pipeline::PolygonPipeline;
pub use polynomial::{
    cubic_discriminant, cubic_real_roots, quadratic_discriminant, quadratic_real_roots,
    quartic_discriminant, quartic_real_roots, CubicRealPolynomial, QuadraticRealPolynomial,
    QuarticRealPolynomial,
};
pub use polyline_geometry::{PolylineGeometry, PolylineGeometryOptions};
pub use polyline_geometry_updater::{
    DynamicPolylineGeometryUpdater, PolylineFillGeometryInstance, PolylineGeometryUpdater,
    PolylineUpdaterOptions,
};
pub use polyline_graphics::{
    PolylineGraphics, PolylineGraphicsOptions, PolylineGraphicsValues,
};
pub use polyline_pipeline::{
    PolylineArcOptions, PolylineHeight, PolylinePipeline, PolylineSegments,
};
pub use polyline_volume_geometry::{PolylineVolumeGeometry, PolylineVolumeGeometryOptions};
pub use polyline_volume_geometry_library::PolylineVolumeGeometryLibrary;
pub use polyline_volume_geometry_updater::{
    DynamicPolylineVolumeGeometryUpdater, PolylineVolumeFillGeometryInstance,
    PolylineVolumeGeometryUpdater, PolylineVolumeOutlineGeometryInstance,
    PolylineVolumeUpdaterOptions,
};
pub use polyline_volume_graphics::{
    PolylineVolumeGraphics, PolylineVolumeGraphicsOptions, PolylineVolumeGraphicsValues,
};
pub use polyline_volume_outline_geometry::{
    PolylineVolumeOutlineGeometry, PolylineVolumeOutlineGeometryOptions,
};
pub use projection::{GeographicProjection, MapProjection, WebMercatorProjection};
pub use property::{
    CallbackPositionProperty, CallbackProperty, CompositePositionProperty, CompositeProperty,
    ConstantPositionProperty, ConstantProperty, DynPositionProperty, DynProperty,
    PositionProperty, PositionPropertyArray, PositionPropertyInterval, Property, PropertyArray,
    PropertyInterval, PropertyCallback,
    TimeIntervalCollectionPositionProperty, TimeIntervalCollectionProperty,
};
pub use property_bag::PropertyBag;
pub use sampled_property::{
    ExtrapolationType, InterpolationAlgorithm, Rotation, Sampleable, SampledPositionProperty,
    SampledProperty,
};
pub use node_transformation_property::{
    NodeTransformationProperty, NodeTransformationPropertyOptions,
};
pub use velocity_properties::{VelocityOrientationProperty, VelocityVectorProperty};
pub use quantized_mesh_terrain_data::{QuantizedMeshTerrainData, QuantizedMeshTerrainDataOptions};
pub use quaternion::{HeadingPitchRoll, Quaternion};
pub use quaternion_spline::QuaternionSpline;
pub use queue::Queue;
pub use ray::Ray;
pub use reference_frame::ReferenceFrame;
pub use rectangle::{GeoRectangle, GeoRectangle as Rectangle};
pub use rectangle_geometry::{RectangleGeometry, RectangleGeometryOptions};
pub use rectangle_geometry_library::{RectangleGeometryLibrary, RectangleOptionsComputed};
pub use rectangle_geometry_updater::{
    DynamicRectangleGeometryUpdater, RectangleFillGeometryInstance, RectangleGeometryUpdater,
    RectangleOutlineGeometryInstance, RectangleUpdaterOptions,
};
pub use static_geometry_color_batch::StaticGeometryColorBatch;
pub use static_geometry_per_material_batch::{
    BatchGeometryUpdater, StaticGeometryPerMaterialBatch,
};
pub use static_ground_geometry_color_batch::{
    GroundColorSubBatch, StaticGroundGeometryColorBatch,
};
pub use static_ground_geometry_per_material_batch::{
    GroundMaterialKey, GroundMaterialSubBatch, StaticGroundGeometryPerMaterialBatch,
};
pub use static_ground_polyline_per_material_batch::StaticGroundPolylinePerMaterialBatch;
pub use static_outline_geometry_batch::StaticOutlineGeometryBatch;
pub use reference_property::{ReferenceProperty, ResolvedPropertyTarget};
pub use rectangle_graphics::{
    RectangleGraphics, RectangleGraphicsOptions, RectangleGraphicsValues,
};
pub use rectangle_outline_geometry::{
    RectangleOutlineGeometry, RectangleOutlineGeometryOptions,
};
pub use rectangle_collision_checker::RectangleCollisionChecker;
pub use request::{Request, RequestOptions, RequestState, RequestType};
pub use request_error_event::{parse_response_headers, IntoHeaderStr, RequestErrorEvent};
pub use request_scheduler::{
    get_server_key, RequestScheduler, RequestSchedulerStatistics,
};
pub use s2_cell::S2Cell;
pub use scalar::{HeadingPitchRange, NearFarScalar};
pub use scene_mode::SceneMode;
pub use shadow_mode::ShadowMode;
pub use split_direction::SplitDirection;
pub use show_geometry_instance_attribute::ShowGeometryInstanceAttribute;
pub use simple_polyline_geometry::{SimplePolylineGeometry, SimplePolylineGeometryOptions};
pub use simon1994_planetary_positions::Simon1994PlanetaryPositions;
pub use sphere::PlaneIntersection;
pub use sphere_geometry::{SphereGeometry, SphereOutlineGeometry};
pub use spherical::Spherical;
pub use spline::{InvalidPointType, Spline, SplinePoint, SplinePointType};
pub use srgb_to_linear::srgb_to_linear;
pub use stepped_spline::SteppedSpline;
pub use stereographic::{
    Stereographic, HALF_UNIT_SPHERE, NORTH_POLE, NORTH_POLE_TANGENT_PLANE, SOUTH_POLE,
    SOUTH_POLE_TANGENT_PLANE,
};
pub use subdivide_array::subdivide_array;
pub use terrain_encoding::{
    TerrainAttribute, TerrainAttributeLocations, TerrainEncoding, TerrainQuantization,
};
pub use terrain_offset_property::TerrainOffsetProperty;
pub use arcgis_terrain_provider::{
    ArcGISMetadata, ArcGISMetadataExtent, ArcGISMetadataLod, ArcGISMetadataSpatialReference,
    ArcGISMetadataTileInfo, ArcGISTiledElevationTerrainProvider, ArcGISTilingScheme,
};
pub use cesium_3d_tiles_terrain_data::{
    Cesium3DTilesTerrainData, Cesium3DTilesTerrainDataOptions,
};
pub use cesium_3d_tiles_terrain_provider::{
    Cesium3DTilesTerrainProvider, Cesium3DTilesTerrainProviderOptions,
};
pub use google_earth_enterprise_metadata::{
    decode_google_earth_enterprise_data, GoogleEarthEnterpriseMetadata,
    GoogleEarthEnterpriseTileInformation,
};
pub use google_earth_enterprise_terrain_data::{
    GoogleEarthEnterpriseTerrainData, GoogleEarthEnterpriseTerrainDataOptions,
};
pub use google_earth_enterprise_terrain_provider::{
    GoogleEarthEnterpriseTerrainProvider, GoogleEarthEnterpriseTerrainProviderOptions,
};
pub use cesium_terrain_provider::{
    CesiumTerrainData, CesiumTerrainFormat, CesiumTerrainLayerJson, CesiumTerrainProvider,
    CesiumTerrainProviderOptions, CesiumTerrainTilingScheme, TileRange,
};
pub use create_material_property_descriptor::{
    create_material_property, MaterialPropertyDescriptor, MaterialValueInput,
};
pub use create_world_bathymetry_async::{
    create_world_bathymetry_async, CreateWorldBathymetryOptions,
};
pub use create_world_terrain_async::{
    create_world_terrain_async, CreateWorldTerrainOptions,
};
pub use resize_image_to_next_power_of_two::{
    resize_image_to_next_power_of_two, ImageBuffer, ImageDimensions,
};
pub use sample_terrain::{
    sample_terrain, sample_terrain_most_detailed, sample_terrain_most_detailed_sync,
    sample_terrain_sync,
};
pub use screen_space_event_handler::{
    get_input_event_key, InputAction, KeyboardEventModifier, MotionEvent, MouseButton,
    PinchMovementEvent, PositionedEvent, ScreenSpaceEventHandler, ScreenSpaceEventType,
};
pub use task_processor::{
    DEFAULT_WORKER_MODULE_PREFIX, TaskCompletedCallback, TaskError, TaskProcessor, WasmLoaderConfig,
    WasmOptions, WorkerHandler,
};
pub use write_text_to_canvas::{
    write_text_to_canvas, CanvasTextResult, TextDimensions, WriteTextOptions,
};
pub use image_from_typed_array::{
    get_image_from_typed_array, load_image_from_typed_array, load_image_from_typed_array_sync,
    LoadImageFromTypedArrayOptions,
};
pub use ktx2_transcoder::{
    get_ktx2_supported_formats, load_ktx2, load_ktx2_url, set_ktx2_supported_formats,
    KTX2SupportedFormats, KTX2TranscodeResult, KTX2Transcoder, KTX2_IDENTIFIER,
};
pub use default_proxy::{DefaultProxy, Proxy};
pub use resource::{
    Blob, DataUriPayload, DerivedResourceOptions, QueryValue, Resource, ResourceOptions,
    RetryCallback,
};
pub use ion::Ion;
pub use ion_resource::{
    IonAttribution, IonEndpoint, IonEndpointOptions, IonRefreshCallback, IonResource,
    IonResourceOptions,
};
pub use terrain_mesh::TerrainMesh;
pub use terrain_picker::{TerrainPicker, TerrainPickerNode};
pub use terrain_provider::{
    CustomHeightmapGeometryCallback, CustomHeightmapTerrainProvider,
    CustomHeightmapTerrainProviderOptions, EllipsoidTerrainProvider, TerrainProvider,
    HEIGHTMAP_TERRAIN_QUALITY,
};
pub use time_constants::{TimeConstants, *};
pub use time_interval::TimeInterval;
pub use time_interval_collection::TimeIntervalCollection;
pub use tracking_reference_frame::TrackingReferenceFrame;
pub use entity::{Entity, Mergeable};
pub use entity_cluster::{EntityCluster, EntityClusterOptions};
pub use entity_view::EntityView;
pub use entity_collection::EntityCollection;
pub use composite_entity_collection::CompositeEntityCollection;
pub use iso8601::Iso8601;
pub use tile_availability::{
    QuadtreeNode, RectangleWithLevel, TileAvailability, TileScheme,
};
pub use tiling::{GeographicTilingScheme, NativeRectangle, TilingScheme, WebMercatorTilingScheme};
pub use tipsify::Tipsify;
pub use tridiagonal_system_solver::TridiagonalSystemSolver;
pub use translation_rotation_scale::TranslationRotationScale;
pub use typed_array_helpers::{get_json_from_typed_array, get_string_from_typed_array};
pub use uri_helpers::{
    get_absolute_uri, get_base_uri, get_extension_from_uri, get_filename_from_uri,
    get_page_location, is_blob_uri, is_cross_origin_url, is_data_uri, object_to_query,
    percent_decode, percent_encode, query_to_object, set_page_location,
};
pub use vertex_format::VertexFormat;
pub use vertical_exaggeration::VerticalExaggeration;
pub use vector_provider::{
    BufferPoint, BufferPointCollection, BufferPointCollectionOptions, BufferPointMaterial,
    BufferPolygon, BufferPolygonCollection, BufferPolygonCollectionOptions, BufferPolygonMaterial,
    BufferPolyline, BufferPolylineCollection, BufferPolylineCollectionOptions,
    BufferPolylineMaterial, HeightReference, VectorDirtyRegion, VectorPipeline, VectorProvider,
    VectorProviderOptions, VectorRing, VectorSegment, VectorTileData, WidthUnits,
    MAXIMUM_GROUND_WIDTH_ANGLE,
};
pub use wall_geometry::{WallGeometry, WallOutlineGeometry};
pub use wall_geometry_updater::{
    DynamicWallGeometryUpdater, WallFillGeometryInstance, WallGeometryUpdater,
    WallOutlineGeometryInstance, WallUpdaterOptions,
};
pub use wall_graphics::{WallGraphics, WallGraphicsOptions, WallGraphicsValues};
pub use warnings::{deprecation_warning, one_time_warning, reset_warnings};
pub use winding_order::WindingOrder;
pub use wireframe_index_generator::WireframeIndexGenerator;

pub const WGS84_A: f64 = 6_378_137.0;
pub const WGS84_B: f64 = 6_356_752.314_245_179;
const E2: f64 = 1.0 - (WGS84_B * WGS84_B) / (WGS84_A * WGS84_A);

#[derive(Debug, Error)]
#[error("invalid coordinate, camera, or degenerate transform")]
pub struct MathError;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Cartographic {
    pub longitude: f64,
    pub latitude: f64,
    pub height: f64,
}

impl std::fmt::Display for Cartographic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.longitude, self.latitude, self.height)
    }
}
impl Cartographic {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    pub const fn new(longitude: f64, latitude: f64, height: f64) -> Self {
        Self {
            longitude,
            latitude,
            height,
        }
    }
    pub const fn from_radians(longitude: f64, latitude: f64) -> Self {
        Self {
            longitude,
            latitude,
            height: 0.0,
        }
    }
    pub const fn from_radians_with_height(
        longitude: f64,
        latitude: f64,
        height: Option<f64>,
    ) -> Self {
        Self {
            longitude,
            latitude,
            height: match height {
                Some(h) => h,
                None => 0.0,
            },
        }
    }
    pub fn to_cartesian(&self, ellipsoid: Option<&Ellipsoid>) -> Cartesian3 {
        let e = ellipsoid.copied().unwrap_or(Ellipsoid::WGS84);
        e.cartographic_to_cartesian(*self)
            .map(Cartesian3::from)
            .unwrap_or(Cartesian3::ZERO)
    }
    pub fn from_cartesian(cartesian: Cartesian3, ellipsoid: Option<&Ellipsoid>) -> Option<Self> {
        let e = ellipsoid.copied().unwrap_or(Ellipsoid::WGS84);
        e.cartesian_to_cartographic(DVec3::from(cartesian))
    }
    pub fn equals(&self, other: Option<&Self>) -> bool {
        match other {
            Some(o) => {
                self.longitude == o.longitude
                    && self.latitude == o.latitude
                    && self.height == o.height
            }
            None => false,
        }
    }
    pub fn equals_epsilon(&self, other: Option<&Self>, epsilon: f64) -> bool {
        match other {
            Some(o) => {
                (self.longitude - o.longitude).abs() <= epsilon
                    && (self.latitude - o.latitude).abs() <= epsilon
                    && (self.height - o.height).abs() <= epsilon
            }
            None => false,
        }
    }
    pub const fn from_degrees(longitude: f64, latitude: f64, height: Option<f64>) -> Self {
        Self {
            longitude: longitude.to_radians(),
            latitude: latitude.to_radians(),
            height: match height {
                Some(h) => h,
                None => 0.0,
            },
        }
    }
    pub fn is_valid_height(&self) -> bool {
        !self.height.is_nan()
    }
    pub fn radians(longitude: f64, latitude: f64, height: f64) -> Result<Self, MathError> {
        if !longitude.is_finite()
            || !latitude.is_finite()
            || !height.is_finite()
            || latitude.abs() > std::f64::consts::FRAC_PI_2
        {
            return Err(MathError);
        }
        Ok(Self {
            longitude,
            latitude,
            height,
        })
    }
    pub fn degrees(lon: f64, lat: f64, height: f64) -> Result<Self, MathError> {
        Self::radians(lon.to_radians(), lat.to_radians(), height)
    }
    pub fn to_ecef(self) -> DVec3 {
        let (sin_lat, cos_lat) = self.latitude.sin_cos();
        let (sin_lon, cos_lon) = self.longitude.sin_cos();
        let n = WGS84_A / (1.0 - E2 * sin_lat * sin_lat).sqrt();
        DVec3::new(
            (n + self.height) * cos_lat * cos_lon,
            (n + self.height) * cos_lat * sin_lon,
            (n * (1.0 - E2) + self.height) * sin_lat,
        )
    }
    /// Rejects the ambiguous deep interior (<1 metre from centre).
    pub fn from_ecef(p: DVec3) -> Result<Self, MathError> {
        if !p.is_finite() || p.length() < 1.0 {
            return Err(MathError);
        }
        let xy = p.x.hypot(p.y);
        if xy < 1e-9 {
            return Self::radians(
                0.0,
                p.z.signum() * std::f64::consts::FRAC_PI_2,
                p.z.abs() - WGS84_B,
            );
        }
        // Bowring initial estimate, followed by a fixed-point correction.
        let theta = (p.z * WGS84_A).atan2(xy * WGS84_B);
        let ep2 = (WGS84_A * WGS84_A - WGS84_B * WGS84_B) / (WGS84_B * WGS84_B);
        let mut lat = (p.z + ep2 * WGS84_B * theta.sin().powi(3))
            .atan2(xy - E2 * WGS84_A * theta.cos().powi(3));
        for _ in 0..12 {
            let n = WGS84_A / (1.0 - E2 * lat.sin().powi(2)).sqrt();
            let next = (p.z + E2 * n * lat.sin()).atan2(xy);
            if (next - lat).abs() < 1e-15 {
                lat = next;
                break;
            }
            lat = next;
        }
        let n = WGS84_A / (1.0 - E2 * lat.sin().powi(2)).sqrt();
        let h = xy * lat.cos() + p.z * lat.sin() - n * (1.0 - E2 * lat.sin().powi(2));
        Self::radians(p.y.atan2(p.x), lat, h)
    }
    pub fn enu_to_ecef(self) -> DMat4 {
        let (s, c) = self.longitude.sin_cos();
        let (sl, cl) = self.latitude.sin_cos();
        DMat4::from_cols(
            DVec3::new(-s, c, 0.0).extend(0.0),
            DVec3::new(-sl * c, -sl * s, cl).extend(0.0),
            DVec3::new(cl * c, cl * s, sl).extend(0.0),
            self.to_ecef().extend(1.0),
        )
    }
}

pub fn ray_ellipsoid(origin: DVec3, direction: DVec3) -> Option<f64> {
    if !origin.is_finite() || !direction.is_finite() || direction.length_squared() < 1e-30 {
        return None;
    }
    let axes = DVec3::new(WGS84_A, WGS84_A, WGS84_B);
    let o = origin / axes;
    let d = direction / axes;
    let a = d.dot(d);
    let b = 2.0 * o.dot(d);
    let c = o.dot(o) - 1.0;
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return None;
    }
    let q = -0.5 * (b + disc.sqrt().copysign(b));
    let (a_t, b_t) = if q == 0.0 { (0.0, 0.0) } else { (q / a, c / q) };
    [a_t, b_t]
        .into_iter()
        .filter(|t| *t >= 0.0 && t.is_finite())
        .min_by(f64::total_cmp)
}

/// A numeric interval, including ray intersection parameters.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RayInterval {
    pub start: f64,
    pub stop: f64,
}

impl RayInterval {
    pub const fn new(start: f64, stop: f64) -> Self {
        Self { start, stop }
    }
}

/// Cesium's generic numeric interval, also used for ray intersections.
pub type Interval = RayInterval;

/// The portion of a ray inside an ellipsoid, expressed in ray parameters.
/// An origin inside has a start of zero; an origin on the surface pointing
/// out or tangent has no interval. Direction is not normalized. Radii must
/// be finite and strictly positive. Adapted from CesiumJS (Apache-2.0).
pub fn ray_ellipsoid_interval(
    origin: DVec3,
    direction: DVec3,
    radii: DVec3,
) -> Option<RayInterval> {
    if !origin.is_finite()
        || !direction.is_finite()
        || !radii.is_finite()
        || radii.min_element() <= 0.0
        || direction.length_squared() < 1e-30
    {
        return None;
    }
    let q = origin / radii;
    let w = direction / radii;
    let q2 = q.length_squared();
    let qw = q.dot(w);
    let w2 = w.length_squared();
    if !q2.is_finite() || !qw.is_finite() || !w2.is_finite() || w2 == 0.0 {
        return None;
    }
    let interval = if q2 > 1.0 {
        if qw >= 0.0 {
            return None;
        }
        let difference = q2 - 1.0;
        let product = w2 * difference;
        let qw2 = qw * qw;
        if qw2 < product {
            return None;
        }
        if qw2 == product {
            let root = (difference / w2).sqrt();
            RayInterval {
                start: root,
                stop: root,
            }
        } else {
            let temp = -qw + (qw2 - product).sqrt();
            let a = temp / w2;
            let b = difference / temp;
            RayInterval {
                start: a.min(b),
                stop: a.max(b),
            }
        }
    } else if q2 < 1.0 {
        let discriminant = qw * qw - w2 * (q2 - 1.0);
        RayInterval {
            start: 0.0,
            stop: (-qw + discriminant.sqrt()) / w2,
        }
    } else if qw < 0.0 {
        RayInterval {
            start: 0.0,
            stop: -qw / w2,
        }
    } else {
        return None;
    };
    (interval.start.is_finite() && interval.stop.is_finite()).then_some(interval)
}

pub fn linear_part(m: DMat4) -> DMat3 {
    DMat3::from_cols(
        m.x_axis.truncate(),
        m.y_axis.truncate(),
        m.z_axis.truncate(),
    )
}
/// sqrt(norm1 * normInfinity), a conservative spectral norm bound (including shear).
pub fn scale_bound(a: DMat3) -> f64 {
    let c = [a.x_axis.abs(), a.y_axis.abs(), a.z_axis.abs()];
    let n1 = c.iter().map(|v| v.element_sum()).fold(0.0, f64::max);
    let ni = (c[0] + c[1] + c[2]).max_element();
    (n1 * ni).sqrt()
}
pub fn relative_model_view(model: DMat4, eye: DVec3, camera_to_ecef: DMat3) -> Mat4 {
    let r = camera_to_ecef.transpose();
    let a = r * linear_part(model);
    let t = r * (model.w_axis.truncate() - eye);
    DMat4::from_cols(
        a.x_axis.extend(0.0),
        a.y_axis.extend(0.0),
        a.z_axis.extend(0.0),
        t.extend(1.0),
    )
    .as_mat4()
}
pub fn reverse_z(fovy: f64, aspect: f64, near: f64) -> Result<Mat4, MathError> {
    if fovy <= 0.0
        || !fovy.is_finite()
        || !(0.0..std::f64::consts::PI).contains(&fovy)
        || !aspect.is_finite()
        || aspect <= 0.0
        || !near.is_finite()
        || near <= 0.0
    {
        return Err(MathError);
    }
    let f = (1.0 / (fovy * 0.5).tan()) as f32;
    Ok(Mat4::from_cols(
        Vec4::new(f / aspect as f32, 0.0, 0.0, 0.0),
        Vec4::new(0.0, f, 0.0, 0.0),
        Vec4::new(0.0, 0.0, 0.0, -1.0),
        Vec4::new(0.0, 0.0, near as f32, 0.0),
    ))
}
pub fn reverse_z_ortho(
    half_height: f64,
    aspect: f64,
    near: f64,
    far: f64,
) -> Result<Mat4, MathError> {
    if half_height <= 0.0
        || !half_height.is_finite()
        || !aspect.is_finite()
        || aspect <= 0.0
        || !near.is_finite()
        || !far.is_finite()
        || far <= near
    {
        return Err(MathError);
    }
    let half_width = half_height * aspect;
    let inv_z = (1.0 / (far - near)) as f32;
    Ok(Mat4::from_cols(
        Vec4::new((1.0 / half_width) as f32, 0.0, 0.0, 0.0),
        Vec4::new(0.0, (1.0 / half_height) as f32, 0.0, 0.0),
        Vec4::new(0.0, 0.0, inv_z, 0.0),
        Vec4::new(0.0, 0.0, (far / (far - near)) as f32, 1.0),
    ))
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sphere {
    pub center: DVec3,
    pub radius: f64,
}

pub type BoundingSphere = Sphere;

impl Sphere {
    pub fn new(center: impl Into<DVec3>, radius: f64) -> Self {
        Self {
            center: center.into(),
            radius,
        }
    }
    pub fn transformed(self, m: DMat4) -> Self {
        Self {
            center: m.transform_point3(self.center),
            radius: self.radius * scale_bound(linear_part(m)),
        }
    }
    pub fn distance(self, p: DVec3) -> f64 {
        (p.distance(self.center) - self.radius).max(0.0)
    }
    /// Squared distance to the sphere, zero for points inside it.
    pub fn distance_squared_to(self, p: DVec3) -> f64 {
        self.distance(p).powi(2)
    }
    /// Near and far distances along the supplied unit direction.
    pub fn compute_plane_distances(self, position: DVec3, direction: DVec3) -> (f64, f64) {
        let center_distance = direction.dot(self.center - position);
        (center_distance - self.radius, center_distance + self.radius)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub eye: DVec3,
    pub camera_to_ecef: DMat3,
    pub fovy: f64,
    pub near: f64,
    pub width: u32,
    pub height: u32,
}
impl Camera {
    pub fn look_at(
        eye: DVec3,
        target: DVec3,
        up: DVec3,
        width: u32,
        height: u32,
    ) -> Result<Self, MathError> {
        let z = (eye - target).try_normalize().ok_or(MathError)?;
        let x = up.cross(z).try_normalize().ok_or(MathError)?;
        Ok(Self {
            eye,
            camera_to_ecef: DMat3::from_cols(x, z.cross(x), z),
            fovy: Self::cesium_fovy(width, height),
            near: 0.1,
            width,
            height,
        })
    }

    /// Vertical FOV (radians) matching CesiumJS `PerspectiveFrustum` (60° on the wider axis).
    pub fn cesium_fovy(width: u32, height: u32) -> f64 {
        let fov = 60f64.to_radians();
        let aspect = (width.max(1) as f64) / (height.max(1) as f64);
        if aspect <= 1.0 {
            fov
        } else {
            2.0 * ((fov * 0.5).tan() / aspect).atan()
        }
    }
    pub fn projection(self) -> Result<Mat4, MathError> {
        if self.width == 0 || self.height == 0 {
            return Err(MathError);
        }
        let aspect = self.width as f64 / self.height as f64;
        if self.fovy < 0.0 {
            let far = (self.near + (-self.fovy) * 1000.0).max(10_000.0);
            reverse_z_ortho(-self.fovy, aspect, self.near, far)
        } else {
            reverse_z(self.fovy, aspect, self.near)
        }
    }
    pub fn sse(self, sphere: Sphere, error: f64) -> f64 {
        if self.fovy < 0.0 {
            return error * self.height as f64 / (2.0 * (-self.fovy)).max(1e-6);
        }
        error * self.height as f64
            / (2.0 * (self.fovy * 0.5).tan() * sphere.distance(self.eye).max(1e-6))
    }
    pub fn visible(self, s: Sphere) -> bool {
        let p = self.camera_to_ecef.transpose() * (s.center - self.eye);
        if self.fovy < 0.0 {
            let half_h = -self.fovy;
            let half_w = half_h * self.width as f64 / self.height.max(1) as f64;
            return -p.z + s.radius >= self.near
                && p.x.abs() <= half_w + s.radius
                && p.y.abs() <= half_h + s.radius;
        }
        let ty = (self.fovy * 0.5).tan();
        let tx = ty * self.width as f64 / self.height.max(1) as f64;
        // Exact sphere/side-plane distances, conservative for all orientations.
        -p.z + s.radius >= self.near
            && p.x.abs() + p.z * tx <= s.radius * (1.0 + tx * tx).sqrt()
            && p.y.abs() + p.z * ty <= s.radius * (1.0 + ty * ty).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrips() {
        for lat in [-90.0, -89.999, -60.0, 0.0, 60.0, 89.999, 90.0] {
            for lon in [-180.0, -170.0, 0.0, 179.999] {
                for h in [-500.0, 0.0, 10000.0, 36_000_000.0] {
                    let a = Cartographic::degrees(lon, lat, h).unwrap();
                    let b = Cartographic::from_ecef(a.to_ecef()).unwrap();
                    assert!(a.to_ecef().distance(b.to_ecef()) < 1e-6);
                    assert!((a.height - b.height).abs() < 1e-6);
                }
            }
        }
    }
    #[test]
    fn enu_is_orthonormal() {
        let m = Cartographic::degrees(121.0, 31.0, 0.0)
            .unwrap()
            .enu_to_ecef();
        let a = linear_part(m);
        assert!((a.determinant() - 1.0).abs() < 1e-14);
        assert!((a.transpose() * a - DMat3::IDENTITY)
            .to_cols_array()
            .iter()
            .all(|v| v.abs() < 1e-14));
    }
    #[test]
    fn projection_and_relative_translation() {
        let p = reverse_z(1.0, 1.0, 0.1).unwrap();
        for d in [0.1, 1.0, 1e6] {
            let q = p * Vec4::new(0.0, 0.0, -d, 1.0);
            assert!((q.z / q.w - 0.1 / d).abs() < 1e-6);
        }
        let eye = DVec3::new(WGS84_A, 2.0, 3.0);
        let m = relative_model_view(
            DMat4::from_translation(eye + DVec3::X * 0.01),
            eye,
            DMat3::IDENTITY,
        );
        assert!((m.w_axis.x - 0.01).abs() < 1e-7);
        assert!(reverse_z(0.0, 1.0, 0.1).is_err());
    }
    #[test]
    fn ray_and_shear() {
        let t = ray_ellipsoid(DVec3::X * (WGS84_A + 100.0), -DVec3::X).unwrap();
        assert!((t - 100.0).abs() < 1e-7);
        assert!(ray_ellipsoid(DVec3::X * (WGS84_A + 100.0), DVec3::X).is_none());
        assert!(Cartographic::from_ecef(DVec3::ZERO).is_err());
        let a = DMat3::from_cols(DVec3::X, DVec3::new(2.0, 1.0, 0.0), DVec3::Z);
        assert!(scale_bound(a) >= a.mul_vec3(DVec3::new(1.0, 1.0, 0.0).normalize()).length());
    }
}
