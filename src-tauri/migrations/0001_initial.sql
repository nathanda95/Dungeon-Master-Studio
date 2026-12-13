-- DMS / Migration initiale V0.1. SQLite >= 3.38 (STRICT + JSON).
-- SQLx : activer foreign_keys sur CHAQUE connexion avant migration.
-- WAL, busy_timeout, synchronous : configuration de connexion hors migration.
-- Aucune transaction explicite : SQLx gère la transaction de migration.

CREATE TABLE rulesets (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    version TEXT NOT NULL CHECK (length(trim(version)) > 0),
    source_url TEXT,
    license TEXT,
    attribution TEXT,
    built_in INTEGER NOT NULL DEFAULT 0 CHECK (built_in IN (0,1)),
    UNIQUE (name, version)
) STRICT;

CREATE TABLE rule_entries (
    id TEXT PRIMARY KEY NOT NULL,
    ruleset_id TEXT NOT NULL REFERENCES rulesets(id),
    kind TEXT NOT NULL CHECK (length(trim(kind)) > 0),
    source_key TEXT NOT NULL CHECK (length(trim(source_key)) > 0),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    payload_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(payload_json) AND json_type(payload_json) = 'object'),
    source_reference TEXT,
    UNIQUE (ruleset_id, kind, source_key)
) STRICT;

CREATE TABLE asset_files (
    sha256 TEXT PRIMARY KEY NOT NULL CHECK (length(sha256)=64 AND sha256 NOT GLOB '*[^0-9a-f]*'),
    relative_path TEXT NOT NULL CHECK (length(trim(relative_path)) > 0) UNIQUE,
    mime_type TEXT NOT NULL CHECK (length(trim(mime_type)) > 0),
    byte_size INTEGER NOT NULL CHECK (byte_size >= 0),
    width_px INTEGER CHECK (width_px > 0),
    height_px INTEGER CHECK (height_px > 0),
    duration_ms INTEGER CHECK (duration_ms >= 0),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    CHECK ((width_px IS NULL) = (height_px IS NULL))
) STRICT;

CREATE TABLE asset_folders (
    id TEXT PRIMARY KEY NOT NULL,
    parent_id TEXT REFERENCES asset_folders(id) ON DELETE RESTRICT,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    CHECK (parent_id IS NULL OR parent_id <> id)
) STRICT;

CREATE TABLE assets (
    id TEXT PRIMARY KEY NOT NULL,
    file_hash TEXT NOT NULL REFERENCES asset_files(sha256),
    folder_id TEXT REFERENCES asset_folders(id),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    description TEXT NOT NULL DEFAULT '',
    source_url TEXT,
    license TEXT,
    favorite INTEGER NOT NULL DEFAULT 0 CHECK (favorite IN (0,1)),
    archived INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0,1)),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;

CREATE TABLE asset_tags (
    asset_id TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    tag TEXT NOT NULL CHECK (length(trim(tag)) > 0),
    PRIMARY KEY (asset_id, tag)
) STRICT;

CREATE TABLE asset_categories (
    asset_id TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    category TEXT NOT NULL CHECK (category IN ('map','illustration','portrait','token','music','ambience','environment','effect','document','reveal','other')),
    PRIMARY KEY (asset_id, category)
) STRICT;

CREATE TABLE campaigns (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    description TEXT NOT NULL DEFAULT '',
    cover_asset_id TEXT REFERENCES assets(id) ON DELETE RESTRICT,
    ruleset_id TEXT REFERENCES rulesets(id),
    notes TEXT NOT NULL DEFAULT '',
    archived INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0,1)),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;

CREATE TABLE sessions (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    scheduled_at_ms INTEGER,
    status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft','ready','running','suspended','finished','archived')),
    description TEXT NOT NULL DEFAULT '',
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, id),
    FOREIGN KEY (campaign_id) REFERENCES campaigns (id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE characters (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    portrait_asset_id TEXT REFERENCES assets(id) ON DELETE RESTRICT,
    player_name TEXT,
    ancestry TEXT,
    class_name TEXT,
    level INTEGER CHECK (level >= 0),
    armor_class INTEGER,
    hp_current INTEGER,
    hp_max INTEGER CHECK (hp_max >= 0),
    speed_m REAL CHECK (speed_m >= 0),
    sheet_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(sheet_json) AND json_type(sheet_json) = 'object'),
    private_notes TEXT NOT NULL DEFAULT '',
    archived INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0,1)),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, id),
    FOREIGN KEY (campaign_id) REFERENCES campaigns (id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE creature_templates (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    portrait_asset_id TEXT REFERENCES assets(id) ON DELETE RESTRICT,
    source_entry_id TEXT REFERENCES rule_entries(id),
    armor_class INTEGER,
    hp_max INTEGER CHECK (hp_max >= 0),
    speed_m REAL CHECK (speed_m >= 0),
    statblock_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(statblock_json) AND json_type(statblock_json) = 'object'),
    description TEXT NOT NULL DEFAULT '',
    private_notes TEXT NOT NULL DEFAULT '',
    archived INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0,1)),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, id),
    FOREIGN KEY (campaign_id) REFERENCES campaigns (id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE maps (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    image_asset_id TEXT NOT NULL REFERENCES assets(id),
    grid_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(grid_json) AND json_type(grid_json) = 'object'),
    camera_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(camera_json) AND json_type(camera_json) = 'object'),
    private_notes TEXT NOT NULL DEFAULT '',
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, id),
    FOREIGN KEY (campaign_id) REFERENCES campaigns (id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE audio_presets (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, id),
    FOREIGN KEY (campaign_id) REFERENCES campaigns (id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE audio_preset_tracks (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    preset_id TEXT NOT NULL,
    asset_id TEXT NOT NULL REFERENCES assets(id),
    channel TEXT NOT NULL CHECK (channel IN ('music','ambience','environment','effects')),
    gain REAL NOT NULL DEFAULT 1 CHECK (gain BETWEEN 0 AND 1),
    loop INTEGER NOT NULL DEFAULT 0 CHECK (loop IN (0,1)),
    sort_order INTEGER NOT NULL CHECK (sort_order >= 0),
    FOREIGN KEY (campaign_id, preset_id) REFERENCES audio_presets (campaign_id, id) ON DELETE CASCADE,
    UNIQUE (preset_id, sort_order)
) STRICT;

CREATE TABLE playlists (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    mode TEXT NOT NULL DEFAULT 'sequential' CHECK (mode IN ('sequential','repeat_all','repeat_one','shuffle')),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, id),
    FOREIGN KEY (campaign_id) REFERENCES campaigns (id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE playlist_items (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    playlist_id TEXT NOT NULL,
    asset_id TEXT NOT NULL REFERENCES assets(id),
    sort_order INTEGER NOT NULL CHECK (sort_order >= 0),
    FOREIGN KEY (campaign_id, playlist_id) REFERENCES playlists (campaign_id, id) ON DELETE CASCADE,
    UNIQUE (playlist_id, sort_order)
) STRICT;

CREATE TABLE soundboard_buttons (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    asset_id TEXT NOT NULL REFERENCES assets(id),
    icon TEXT,
    color TEXT,
    category TEXT,
    gain REAL NOT NULL DEFAULT 1 CHECK (gain BETWEEN 0 AND 1),
    behavior TEXT NOT NULL DEFAULT 'overlap' CHECK (behavior IN ('overlap','restart','ignore')),
    shortcut TEXT,
    favorite INTEGER NOT NULL DEFAULT 0 CHECK (favorite IN (0,1)),
    sort_order INTEGER NOT NULL CHECK (sort_order >= 0),
    UNIQUE (campaign_id, id),
    FOREIGN KEY (campaign_id) REFERENCES campaigns (id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE reveal_definitions (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    internal_name TEXT NOT NULL CHECK (length(trim(internal_name)) > 0),
    image_asset_id TEXT NOT NULL REFERENCES assets(id),
    sound_asset_id TEXT REFERENCES assets(id) ON DELETE RESTRICT,
    public_name TEXT,
    public_description TEXT,
    private_notes TEXT NOT NULL DEFAULT '',
    category TEXT,
    title TEXT,
    style_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(style_json) AND json_type(style_json) = 'object'),
    animation_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(animation_json) AND json_type(animation_json) = 'object'),
    default_transform_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(default_transform_json) AND json_type(default_transform_json) = 'object'),
    duration_ms INTEGER CHECK (duration_ms > 0),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, id),
    FOREIGN KEY (campaign_id) REFERENCES campaigns (id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE reveal_groups (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    title TEXT,
    sound_asset_id TEXT REFERENCES assets(id) ON DELETE RESTRICT,
    interval_ms INTEGER NOT NULL DEFAULT 250 CHECK (interval_ms >= 0),
    options_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(options_json) AND json_type(options_json) = 'object'),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, id),
    FOREIGN KEY (campaign_id) REFERENCES campaigns (id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE reveal_group_items (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    group_id TEXT NOT NULL,
    definition_id TEXT NOT NULL,
    sort_order INTEGER NOT NULL CHECK (sort_order >= 0),
    overrides_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(overrides_json) AND json_type(overrides_json) = 'object'),
    FOREIGN KEY (campaign_id, group_id) REFERENCES reveal_groups (campaign_id, id) ON DELETE CASCADE,
    FOREIGN KEY (campaign_id, definition_id) REFERENCES reveal_definitions (campaign_id, id) ON DELETE RESTRICT,
    UNIQUE (group_id, sort_order)
) STRICT;

CREATE TABLE encounter_templates (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    audio_preset_id TEXT,
    reward_group_id TEXT,
    private_notes TEXT NOT NULL DEFAULT '',
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, id),
    FOREIGN KEY (campaign_id) REFERENCES campaigns (id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, audio_preset_id) REFERENCES audio_presets (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, reward_group_id) REFERENCES reveal_groups (campaign_id, id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE encounter_members (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    encounter_id TEXT NOT NULL,
    creature_id TEXT,
    character_id TEXT,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    token_asset_id TEXT REFERENCES assets(id) ON DELETE RESTRICT,
    initial_state_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(initial_state_json) AND json_type(initial_state_json) = 'object'),
    sort_order INTEGER NOT NULL CHECK (sort_order >= 0),
    is_public INTEGER NOT NULL DEFAULT 0 CHECK (is_public IN (0,1)),
    UNIQUE (campaign_id, id),
    FOREIGN KEY (campaign_id, encounter_id) REFERENCES encounter_templates (campaign_id, id) ON DELETE CASCADE,
    FOREIGN KEY (campaign_id, creature_id) REFERENCES creature_templates (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, character_id) REFERENCES characters (campaign_id, id) ON DELETE RESTRICT,
    CHECK (creature_id IS NULL OR character_id IS NULL),
    UNIQUE (encounter_id, sort_order)
) STRICT;

CREATE TABLE scene_templates (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    kind TEXT NOT NULL CHECK (kind IN ('map','illustration','portrait','document','empty')),
    map_id TEXT,
    image_asset_id TEXT REFERENCES assets(id) ON DELETE RESTRICT,
    audio_preset_id TEXT,
    encounter_id TEXT,
    config_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(config_json) AND json_type(config_json) = 'object'),
    private_notes TEXT NOT NULL DEFAULT '',
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, id),
    FOREIGN KEY (campaign_id) REFERENCES campaigns (id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, map_id) REFERENCES maps (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, audio_preset_id) REFERENCES audio_presets (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, encounter_id) REFERENCES encounter_templates (campaign_id, id) ON DELETE RESTRICT,
    CHECK ((kind='map' AND map_id IS NOT NULL AND image_asset_id IS NULL) OR (kind IN ('illustration','portrait','document') AND map_id IS NULL AND image_asset_id IS NOT NULL) OR (kind='empty' AND map_id IS NULL AND image_asset_id IS NULL))
) STRICT;

CREATE TABLE scene_template_tokens (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    scene_id TEXT NOT NULL,
    image_asset_id TEXT REFERENCES assets(id) ON DELETE RESTRICT,
    character_id TEXT,
    encounter_member_id TEXT,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    x REAL NOT NULL,
    y REAL NOT NULL,
    width REAL NOT NULL CHECK (width > 0),
    height REAL NOT NULL CHECK (height > 0),
    rotation_deg REAL NOT NULL DEFAULT 0,
    z_index INTEGER NOT NULL DEFAULT 0,
    is_public INTEGER NOT NULL DEFAULT 0 CHECK (is_public IN (0,1)),
    locked INTEGER NOT NULL DEFAULT 0 CHECK (locked IN (0,1)),
    style_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(style_json) AND json_type(style_json) = 'object'),
    FOREIGN KEY (campaign_id, scene_id) REFERENCES scene_templates (campaign_id, id) ON DELETE CASCADE,
    FOREIGN KEY (campaign_id, character_id) REFERENCES characters (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, encounter_member_id) REFERENCES encounter_members (campaign_id, id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE scene_template_fog (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    scene_id TEXT NOT NULL,
    sequence INTEGER NOT NULL CHECK (sequence > 0),
    mode TEXT NOT NULL CHECK (mode IN ('reveal','hide')),
    shape TEXT NOT NULL CHECK (shape IN ('brush','rectangle','polygon','all')),
    points_json TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(points_json) AND json_type(points_json) = 'array'),
    brush_radius REAL CHECK (brush_radius > 0),
    FOREIGN KEY (campaign_id, scene_id) REFERENCES scene_templates (campaign_id, id) ON DELETE CASCADE,
    UNIQUE (scene_id, sequence),
    CHECK ((shape='brush' AND brush_radius IS NOT NULL) OR (shape<>'brush' AND brush_radius IS NULL))
) STRICT;

CREATE TABLE scene_template_reveals (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    scene_id TEXT NOT NULL,
    definition_id TEXT,
    group_id TEXT,
    sort_order INTEGER NOT NULL CHECK (sort_order >= 0),
    FOREIGN KEY (campaign_id, scene_id) REFERENCES scene_templates (campaign_id, id) ON DELETE CASCADE,
    FOREIGN KEY (campaign_id, definition_id) REFERENCES reveal_definitions (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, group_id) REFERENCES reveal_groups (campaign_id, id) ON DELETE RESTRICT,
    CHECK ((definition_id IS NULL) <> (group_id IS NULL)),
    UNIQUE (scene_id, sort_order)
) STRICT;

CREATE TABLE session_scenes (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    template_id TEXT,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    kind TEXT NOT NULL CHECK (kind IN ('map','illustration','portrait','document','empty')),
    image_asset_id TEXT REFERENCES assets(id) ON DELETE RESTRICT,
    audio_preset_id TEXT,
    encounter_id TEXT,
    sort_order INTEGER NOT NULL CHECK (sort_order >= 0),
    config_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(config_json) AND json_type(config_json) = 'object'),
    private_notes TEXT NOT NULL DEFAULT '',
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, session_id, id),
    FOREIGN KEY (campaign_id, session_id) REFERENCES sessions (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, template_id) REFERENCES scene_templates (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, audio_preset_id) REFERENCES audio_presets (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, encounter_id) REFERENCES encounter_templates (campaign_id, id) ON DELETE RESTRICT,
    CHECK ((kind IN ('illustration','portrait','document') AND image_asset_id IS NOT NULL) OR (kind IN ('map','empty') AND image_asset_id IS NULL)),
    UNIQUE (session_id, sort_order)
) STRICT;

CREATE TABLE session_scene_reveals (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    scene_id TEXT NOT NULL,
    definition_id TEXT,
    group_id TEXT,
    sort_order INTEGER NOT NULL CHECK (sort_order >= 0),
    FOREIGN KEY (campaign_id, session_id, scene_id) REFERENCES session_scenes (campaign_id, session_id, id) ON DELETE CASCADE,
    FOREIGN KEY (campaign_id, definition_id) REFERENCES reveal_definitions (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, group_id) REFERENCES reveal_groups (campaign_id, id) ON DELETE RESTRICT,
    CHECK ((definition_id IS NULL) <> (group_id IS NULL)),
    UNIQUE (scene_id, sort_order)
) STRICT;

CREATE TABLE map_instances (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    scene_id TEXT NOT NULL UNIQUE,
    map_id TEXT,
    image_asset_id TEXT NOT NULL REFERENCES assets(id),
    grid_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(grid_json) AND json_type(grid_json) = 'object'),
    gm_camera_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(gm_camera_json) AND json_type(gm_camera_json) = 'object'),
    public_camera_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(public_camera_json) AND json_type(public_camera_json) = 'object'),
    fog_enabled INTEGER NOT NULL DEFAULT 1 CHECK (fog_enabled IN (0,1)),
    fog_base TEXT NOT NULL DEFAULT 'hidden' CHECK (fog_base IN ('hidden','visible')),
    fog_cursor INTEGER NOT NULL DEFAULT 0 CHECK (fog_cursor >= 0),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, session_id, id),
    FOREIGN KEY (campaign_id, session_id, scene_id) REFERENCES session_scenes (campaign_id, session_id, id) ON DELETE CASCADE,
    FOREIGN KEY (campaign_id, map_id) REFERENCES maps (campaign_id, id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE fog_operations (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    map_instance_id TEXT NOT NULL,
    sequence INTEGER NOT NULL CHECK (sequence > 0),
    mode TEXT NOT NULL CHECK (mode IN ('reveal','hide')),
    shape TEXT NOT NULL CHECK (shape IN ('brush','rectangle','polygon','all')),
    points_json TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(points_json) AND json_type(points_json) = 'array'),
    brush_radius REAL CHECK (brush_radius > 0),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    FOREIGN KEY (campaign_id, session_id, map_instance_id) REFERENCES map_instances (campaign_id, session_id, id) ON DELETE CASCADE,
    UNIQUE (map_instance_id, sequence),
    CHECK ((shape='brush' AND brush_radius IS NOT NULL) OR (shape<>'brush' AND brush_radius IS NULL))
) STRICT;

CREATE TABLE tokens (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    map_instance_id TEXT NOT NULL,
    image_asset_id TEXT REFERENCES assets(id) ON DELETE RESTRICT,
    character_id TEXT,
    encounter_member_id TEXT,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    x REAL NOT NULL,
    y REAL NOT NULL,
    width REAL NOT NULL CHECK (width > 0),
    height REAL NOT NULL CHECK (height > 0),
    rotation_deg REAL NOT NULL DEFAULT 0,
    z_index INTEGER NOT NULL DEFAULT 0,
    is_public INTEGER NOT NULL DEFAULT 0 CHECK (is_public IN (0,1)),
    locked INTEGER NOT NULL DEFAULT 0 CHECK (locked IN (0,1)),
    style_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(style_json) AND json_type(style_json) = 'object'),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, session_id, id),
    FOREIGN KEY (campaign_id, session_id, map_instance_id) REFERENCES map_instances (campaign_id, session_id, id) ON DELETE CASCADE,
    FOREIGN KEY (campaign_id, character_id) REFERENCES characters (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, encounter_member_id) REFERENCES encounter_members (campaign_id, id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE map_annotations (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    map_instance_id TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('text','marker','drawing','zone','secret')),
    geometry_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(geometry_json) AND json_type(geometry_json) = 'object'),
    style_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(style_json) AND json_type(style_json) = 'object'),
    public_text TEXT,
    private_text TEXT,
    is_public INTEGER NOT NULL DEFAULT 0 CHECK (is_public IN (0,1)),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    FOREIGN KEY (campaign_id, session_id, map_instance_id) REFERENCES map_instances (campaign_id, session_id, id) ON DELETE CASCADE,
    CHECK (kind <> 'secret' OR is_public=0)
) STRICT;

CREATE TABLE combats (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    scene_id TEXT,
    encounter_id TEXT,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    status TEXT NOT NULL DEFAULT 'preparing' CHECK (status IN ('preparing','running','suspended','finished')),
    round_number INTEGER NOT NULL DEFAULT 1 CHECK (round_number >= 0),
    active_participant_id TEXT,
    public_options_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(public_options_json) AND json_type(public_options_json) = 'object'),
    private_notes TEXT NOT NULL DEFAULT '',
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, session_id, id),
    FOREIGN KEY (campaign_id, session_id) REFERENCES sessions (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, session_id, scene_id) REFERENCES session_scenes (campaign_id, session_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, encounter_id) REFERENCES encounter_templates (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (id, active_participant_id) REFERENCES combat_participants (combat_id, id) ON DELETE RESTRICT DEFERRABLE INITIALLY DEFERRED,
    CHECK (status <> 'running' OR active_participant_id IS NOT NULL)
) STRICT;

CREATE TABLE combat_participants (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    combat_id TEXT NOT NULL,
    character_id TEXT,
    creature_id TEXT,
    token_id TEXT,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    portrait_asset_id TEXT REFERENCES assets(id) ON DELETE RESTRICT,
    initiative INTEGER,
    sort_order INTEGER NOT NULL CHECK (sort_order >= 0),
    hp_current INTEGER,
    hp_max INTEGER CHECK (hp_max >= 0),
    hp_temp INTEGER NOT NULL DEFAULT 0 CHECK (hp_temp >= 0),
    armor_class INTEGER,
    speed_m REAL CHECK (speed_m >= 0),
    is_public INTEGER NOT NULL DEFAULT 0 CHECK (is_public IN (0,1)),
    health_status TEXT NOT NULL DEFAULT 'normal',
    sheet_snapshot_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(sheet_snapshot_json) AND json_type(sheet_snapshot_json) = 'object'),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, session_id, id),
    UNIQUE (combat_id, id),
    FOREIGN KEY (campaign_id, session_id, combat_id) REFERENCES combats (campaign_id, session_id, id) ON DELETE CASCADE,
    FOREIGN KEY (campaign_id, character_id) REFERENCES characters (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, creature_id) REFERENCES creature_templates (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, session_id, token_id) REFERENCES tokens (campaign_id, session_id, id) ON DELETE RESTRICT,
    CHECK (character_id IS NULL OR creature_id IS NULL),
    UNIQUE (combat_id, sort_order),
    UNIQUE (combat_id, token_id)
) STRICT;

CREATE TABLE combat_conditions (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    participant_id TEXT NOT NULL,
    rule_entry_id TEXT REFERENCES rule_entries(id),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    source TEXT,
    remaining_rounds INTEGER CHECK (remaining_rounds >= 0),
    is_public INTEGER NOT NULL DEFAULT 0 CHECK (is_public IN (0,1)),
    notes TEXT NOT NULL DEFAULT '',
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    FOREIGN KEY (campaign_id, session_id, participant_id) REFERENCES combat_participants (campaign_id, session_id, id) ON DELETE CASCADE
) STRICT;

CREATE TABLE combat_concentrations (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    participant_id TEXT NOT NULL UNIQUE,
    rule_entry_id TEXT REFERENCES rule_entries(id),
    spell_name TEXT NOT NULL CHECK (length(trim(spell_name)) > 0),
    source TEXT,
    remaining_rounds INTEGER CHECK (remaining_rounds >= 0),
    is_public INTEGER NOT NULL DEFAULT 0 CHECK (is_public IN (0,1)),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    FOREIGN KEY (campaign_id, session_id, participant_id) REFERENCES combat_participants (campaign_id, session_id, id) ON DELETE CASCADE
) STRICT;

CREATE TABLE combat_history (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    combat_id TEXT NOT NULL,
    participant_id TEXT,
    kind TEXT NOT NULL CHECK (length(trim(kind)) > 0),
    payload_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(payload_json) AND json_type(payload_json) = 'object'),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    FOREIGN KEY (campaign_id, session_id, combat_id) REFERENCES combats (campaign_id, session_id, id) ON DELETE CASCADE
) STRICT;

CREATE TABLE reveal_instances (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    definition_id TEXT,
    source_scene_id TEXT,
    group_id TEXT,
    image_asset_id TEXT NOT NULL REFERENCES assets(id),
    sound_asset_id TEXT REFERENCES assets(id) ON DELETE RESTRICT,
    public_name TEXT,
    public_description TEXT,
    style_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(style_json) AND json_type(style_json) = 'object'),
    animation_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(animation_json) AND json_type(animation_json) = 'object'),
    x REAL NOT NULL CHECK (x BETWEEN 0 AND 1),
    y REAL NOT NULL CHECK (y BETWEEN 0 AND 1),
    size_relative REAL NOT NULL CHECK (size_relative > 0),
    aspect_override REAL CHECK (aspect_override > 0),
    rotation_deg REAL NOT NULL DEFAULT 0,
    z_index INTEGER NOT NULL DEFAULT 0,
    pinned INTEGER NOT NULL DEFAULT 0 CHECK (pinned IN (0,1)),
    visibility TEXT NOT NULL DEFAULT 'visible' CHECK (visibility IN ('visible','hidden','removed')),
    remaining_ms INTEGER CHECK (remaining_ms >= 0),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    UNIQUE (campaign_id, session_id, id),
    FOREIGN KEY (campaign_id, session_id) REFERENCES sessions (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, definition_id) REFERENCES reveal_definitions (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, group_id) REFERENCES reveal_groups (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, session_id, source_scene_id) REFERENCES session_scenes (campaign_id, session_id, id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE reveal_discoveries (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    instance_id TEXT NOT NULL UNIQUE,
    scene_id TEXT,
    definition_id TEXT,
    image_asset_id TEXT NOT NULL REFERENCES assets(id),
    public_name TEXT,
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    FOREIGN KEY (campaign_id, session_id) REFERENCES sessions (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, session_id, instance_id) REFERENCES reveal_instances (campaign_id, session_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, session_id, scene_id) REFERENCES session_scenes (campaign_id, session_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, definition_id) REFERENCES reveal_definitions (campaign_id, id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE session_state (
    campaign_id TEXT NOT NULL,
    session_id TEXT PRIMARY KEY NOT NULL,
    live_scene_id TEXT,
    active_combat_id TEXT,
    audio_mix_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(audio_mix_json) AND json_type(audio_mix_json) = 'object'),
    reveal_layer_hidden INTEGER NOT NULL DEFAULT 0 CHECK (reveal_layer_hidden IN (0,1)),
    public_title TEXT,
    title_remaining_ms INTEGER CHECK (title_remaining_ms >= 0),
    revision INTEGER NOT NULL DEFAULT 0 CHECK (revision >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    FOREIGN KEY (campaign_id, session_id) REFERENCES sessions (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, session_id, live_scene_id) REFERENCES session_scenes (campaign_id, session_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, session_id, active_combat_id) REFERENCES combats (campaign_id, session_id, id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE session_audio_tracks (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    asset_id TEXT NOT NULL REFERENCES assets(id),
    channel TEXT NOT NULL CHECK (channel IN ('music','ambience','environment')),
    gain REAL NOT NULL DEFAULT 1 CHECK (gain BETWEEN 0 AND 1),
    loop INTEGER NOT NULL DEFAULT 0 CHECK (loop IN (0,1)),
    position_ms INTEGER NOT NULL DEFAULT 0 CHECK (position_ms >= 0),
    sort_order INTEGER NOT NULL CHECK (sort_order >= 0),
    FOREIGN KEY (campaign_id, session_id) REFERENCES sessions (campaign_id, id) ON DELETE RESTRICT,
    UNIQUE (session_id, channel, sort_order)
) STRICT;

CREATE TABLE journal_notes (
    id TEXT PRIMARY KEY NOT NULL,
    campaign_id TEXT NOT NULL,
    session_id TEXT NOT NULL,
    scene_id TEXT,
    combat_id TEXT,
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    body TEXT NOT NULL DEFAULT '',
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
    FOREIGN KEY (campaign_id, session_id) REFERENCES sessions (campaign_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, session_id, scene_id) REFERENCES session_scenes (campaign_id, session_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (campaign_id, session_id, combat_id) REFERENCES combats (campaign_id, session_id, id) ON DELETE RESTRICT
) STRICT;

CREATE TABLE app_settings (
    key TEXT PRIMARY KEY NOT NULL,
    value_json TEXT NOT NULL CHECK (json_valid(value_json)),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0)
) STRICT;

CREATE TABLE backup_records (
    id TEXT PRIMARY KEY NOT NULL,
    relative_path TEXT NOT NULL CHECK (length(trim(relative_path)) > 0) UNIQUE,
    schema_version TEXT NOT NULL CHECK (length(trim(schema_version)) > 0),
    kind TEXT NOT NULL CHECK (kind IN ('manual','periodic','pre_migration','session_start','session_end')),
    byte_size INTEGER CHECK (byte_size >= 0),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0)
) STRICT;

CREATE UNIQUE INDEX ux_one_running_session ON sessions(status) WHERE status = 'running';
CREATE UNIQUE INDEX ux_one_active_combat_per_session ON combats(session_id) WHERE status IN ('preparing','running');
CREATE INDEX ix_audio_preset_tracks_campaign_id_preset_id ON audio_preset_tracks (campaign_id, preset_id);
CREATE INDEX ix_playlist_items_campaign_id_playlist_id ON playlist_items (campaign_id, playlist_id);
CREATE INDEX ix_reveal_group_items_campaign_id_group_id ON reveal_group_items (campaign_id, group_id);
CREATE INDEX ix_reveal_group_items_campaign_id_definition_id ON reveal_group_items (campaign_id, definition_id);
CREATE INDEX ix_encounter_templates_campaign_id_audio_preset_id ON encounter_templates (campaign_id, audio_preset_id);
CREATE INDEX ix_encounter_templates_campaign_id_reward_group_id ON encounter_templates (campaign_id, reward_group_id);
CREATE INDEX ix_encounter_members_campaign_id_encounter_id ON encounter_members (campaign_id, encounter_id);
CREATE INDEX ix_encounter_members_campaign_id_creature_id ON encounter_members (campaign_id, creature_id);
CREATE INDEX ix_encounter_members_campaign_id_character_id ON encounter_members (campaign_id, character_id);
CREATE INDEX ix_scene_templates_campaign_id_map_id ON scene_templates (campaign_id, map_id);
CREATE INDEX ix_scene_templates_campaign_id_audio_preset_id ON scene_templates (campaign_id, audio_preset_id);
CREATE INDEX ix_scene_templates_campaign_id_encounter_id ON scene_templates (campaign_id, encounter_id);
CREATE INDEX ix_scene_template_tokens_campaign_id_scene_id ON scene_template_tokens (campaign_id, scene_id);
CREATE INDEX ix_scene_template_tokens_campaign_id_character_id ON scene_template_tokens (campaign_id, character_id);
CREATE INDEX ix_scene_template_tokens_campaign_id_encounter_member_id ON scene_template_tokens (campaign_id, encounter_member_id);
CREATE INDEX ix_scene_template_fog_campaign_id_scene_id ON scene_template_fog (campaign_id, scene_id);
CREATE INDEX ix_scene_template_reveals_campaign_id_scene_id ON scene_template_reveals (campaign_id, scene_id);
CREATE INDEX ix_scene_template_reveals_campaign_id_definition_id ON scene_template_reveals (campaign_id, definition_id);
CREATE INDEX ix_scene_template_reveals_campaign_id_group_id ON scene_template_reveals (campaign_id, group_id);
CREATE INDEX ix_session_scenes_campaign_id_template_id ON session_scenes (campaign_id, template_id);
CREATE INDEX ix_session_scenes_campaign_id_audio_preset_id ON session_scenes (campaign_id, audio_preset_id);
CREATE INDEX ix_session_scenes_campaign_id_encounter_id ON session_scenes (campaign_id, encounter_id);
CREATE INDEX ix_session_scene_reveals_campaign_id_session_id_scene_id ON session_scene_reveals (campaign_id, session_id, scene_id);
CREATE INDEX ix_session_scene_reveals_campaign_id_definition_id ON session_scene_reveals (campaign_id, definition_id);
CREATE INDEX ix_session_scene_reveals_campaign_id_group_id ON session_scene_reveals (campaign_id, group_id);
CREATE INDEX ix_map_instances_campaign_id_session_id_scene_id ON map_instances (campaign_id, session_id, scene_id);
CREATE INDEX ix_map_instances_campaign_id_map_id ON map_instances (campaign_id, map_id);
CREATE INDEX ix_fog_operations_campaign_id_session_id_map_instance_id ON fog_operations (campaign_id, session_id, map_instance_id);
CREATE INDEX ix_tokens_campaign_id_session_id_map_instance_id ON tokens (campaign_id, session_id, map_instance_id);
CREATE INDEX ix_tokens_campaign_id_character_id ON tokens (campaign_id, character_id);
CREATE INDEX ix_tokens_campaign_id_encounter_member_id ON tokens (campaign_id, encounter_member_id);
CREATE INDEX ix_map_annotations_campaign_id_session_id_map_instance_id ON map_annotations (campaign_id, session_id, map_instance_id);
CREATE INDEX ix_combats_campaign_id_session_id_scene_id ON combats (campaign_id, session_id, scene_id);
CREATE INDEX ix_combats_campaign_id_encounter_id ON combats (campaign_id, encounter_id);
CREATE INDEX ix_combats_id_active_participant_id ON combats (id, active_participant_id);
CREATE INDEX ix_combat_participants_campaign_id_session_id_combat_id ON combat_participants (campaign_id, session_id, combat_id);
CREATE INDEX ix_combat_participants_campaign_id_character_id ON combat_participants (campaign_id, character_id);
CREATE INDEX ix_combat_participants_campaign_id_creature_id ON combat_participants (campaign_id, creature_id);
CREATE INDEX ix_combat_participants_campaign_id_session_id_token_id ON combat_participants (campaign_id, session_id, token_id);
CREATE INDEX ix_combat_conditions_campaign_id_session_id_participant_id ON combat_conditions (campaign_id, session_id, participant_id);
CREATE INDEX ix_combat_concentrations_campaign_id_session_id_participant_id ON combat_concentrations (campaign_id, session_id, participant_id);
CREATE INDEX ix_combat_history_campaign_id_session_id_combat_id ON combat_history (campaign_id, session_id, combat_id);
CREATE INDEX ix_reveal_instances_campaign_id_definition_id ON reveal_instances (campaign_id, definition_id);
CREATE INDEX ix_reveal_instances_campaign_id_group_id ON reveal_instances (campaign_id, group_id);
CREATE INDEX ix_reveal_instances_campaign_id_session_id_source_scene_id ON reveal_instances (campaign_id, session_id, source_scene_id);
CREATE INDEX ix_reveal_discoveries_campaign_id_session_id ON reveal_discoveries (campaign_id, session_id);
CREATE INDEX ix_reveal_discoveries_campaign_id_session_id_instance_id ON reveal_discoveries (campaign_id, session_id, instance_id);
CREATE INDEX ix_reveal_discoveries_campaign_id_session_id_scene_id ON reveal_discoveries (campaign_id, session_id, scene_id);
CREATE INDEX ix_reveal_discoveries_campaign_id_definition_id ON reveal_discoveries (campaign_id, definition_id);
CREATE INDEX ix_session_state_campaign_id_session_id ON session_state (campaign_id, session_id);
CREATE INDEX ix_session_state_campaign_id_session_id_live_scene_id ON session_state (campaign_id, session_id, live_scene_id);
CREATE INDEX ix_session_state_campaign_id_session_id_active_combat_id ON session_state (campaign_id, session_id, active_combat_id);
CREATE INDEX ix_session_audio_tracks_campaign_id_session_id ON session_audio_tracks (campaign_id, session_id);
CREATE INDEX ix_journal_notes_campaign_id_session_id ON journal_notes (campaign_id, session_id);
CREATE INDEX ix_journal_notes_campaign_id_session_id_scene_id ON journal_notes (campaign_id, session_id, scene_id);
CREATE INDEX ix_journal_notes_campaign_id_session_id_combat_id ON journal_notes (campaign_id, session_id, combat_id);
CREATE INDEX ix_asset_folders_parent_id ON asset_folders (parent_id);
CREATE INDEX ix_assets_file_hash ON assets (file_hash);
CREATE INDEX ix_assets_folder_id ON assets (folder_id);
CREATE INDEX ix_campaigns_cover_asset_id ON campaigns (cover_asset_id);
CREATE INDEX ix_campaigns_ruleset_id ON campaigns (ruleset_id);
CREATE INDEX ix_characters_portrait_asset_id ON characters (portrait_asset_id);
CREATE INDEX ix_creature_templates_portrait_asset_id ON creature_templates (portrait_asset_id);
CREATE INDEX ix_creature_templates_source_entry_id ON creature_templates (source_entry_id);
CREATE INDEX ix_maps_image_asset_id ON maps (image_asset_id);
CREATE INDEX ix_audio_preset_tracks_asset_id ON audio_preset_tracks (asset_id);
CREATE INDEX ix_playlist_items_asset_id ON playlist_items (asset_id);
CREATE INDEX ix_soundboard_buttons_asset_id ON soundboard_buttons (asset_id);
CREATE INDEX ix_reveal_definitions_image_asset_id ON reveal_definitions (image_asset_id);
CREATE INDEX ix_reveal_definitions_sound_asset_id ON reveal_definitions (sound_asset_id);
CREATE INDEX ix_reveal_groups_sound_asset_id ON reveal_groups (sound_asset_id);
CREATE INDEX ix_encounter_members_token_asset_id ON encounter_members (token_asset_id);
CREATE INDEX ix_scene_templates_image_asset_id ON scene_templates (image_asset_id);
CREATE INDEX ix_scene_template_tokens_image_asset_id ON scene_template_tokens (image_asset_id);
CREATE INDEX ix_session_scenes_image_asset_id ON session_scenes (image_asset_id);
CREATE INDEX ix_map_instances_image_asset_id ON map_instances (image_asset_id);
CREATE INDEX ix_tokens_image_asset_id ON tokens (image_asset_id);
CREATE INDEX ix_combat_participants_portrait_asset_id ON combat_participants (portrait_asset_id);
CREATE INDEX ix_combat_conditions_rule_entry_id ON combat_conditions (rule_entry_id);
CREATE INDEX ix_combat_concentrations_rule_entry_id ON combat_concentrations (rule_entry_id);
CREATE INDEX ix_reveal_instances_image_asset_id ON reveal_instances (image_asset_id);
CREATE INDEX ix_reveal_instances_sound_asset_id ON reveal_instances (sound_asset_id);
CREATE INDEX ix_reveal_discoveries_image_asset_id ON reveal_discoveries (image_asset_id);
CREATE INDEX ix_session_audio_tracks_asset_id ON session_audio_tracks (asset_id);
CREATE INDEX ix_sessions_campaign_id_updated_at_ms ON sessions (campaign_id, updated_at_ms);
CREATE INDEX ix_tokens_map_instance_id_z_index ON tokens (map_instance_id, z_index);
CREATE INDEX ix_reveal_instances_session_id_visibility_z_index ON reveal_instances (session_id, visibility, z_index);
CREATE INDEX ix_reveal_discoveries_session_id_created_at_ms ON reveal_discoveries (session_id, created_at_ms);
CREATE INDEX ix_combat_history_combat_id_created_at_ms ON combat_history (combat_id, created_at_ms);
CREATE INDEX ix_journal_notes_session_id_updated_at_ms ON journal_notes (session_id, updated_at_ms);
CREATE INDEX ix_assets_name ON assets (name);
CREATE INDEX ix_characters_campaign_id_name ON characters (campaign_id, name);
CREATE INDEX ix_creature_templates_campaign_id_name ON creature_templates (campaign_id, name);
