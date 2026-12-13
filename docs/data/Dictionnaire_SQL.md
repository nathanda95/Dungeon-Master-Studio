# Annexe A — Dictionnaire physique V0.1

Généré à partir de `0001_initial.sql`. Les déclarations sont la référence exacte. Les contraintes métier supplémentaires figurent dans le DDD.

## `rulesets`

```sql
id TEXT PRIMARY KEY NOT NULL,
name TEXT NOT NULL CHECK (length(trim(name)) > 0),
version TEXT NOT NULL CHECK (length(trim(version)) > 0),
source_url TEXT,
license TEXT,
attribution TEXT,
built_in INTEGER NOT NULL DEFAULT 0 CHECK (built_in IN (0,1)),
UNIQUE (name, version)
```

## `rule_entries`

```sql
id TEXT PRIMARY KEY NOT NULL,
ruleset_id TEXT NOT NULL REFERENCES rulesets(id),
kind TEXT NOT NULL CHECK (length(trim(kind)) > 0),
source_key TEXT NOT NULL CHECK (length(trim(source_key)) > 0),
name TEXT NOT NULL CHECK (length(trim(name)) > 0),
payload_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(payload_json) AND json_type(payload_json) = 'object'),
source_reference TEXT,
UNIQUE (ruleset_id, kind, source_key)
```

## `asset_files`

```sql
sha256 TEXT PRIMARY KEY NOT NULL CHECK (length(sha256)=64 AND sha256 NOT GLOB '*[^0-9a-f]*'),
relative_path TEXT NOT NULL CHECK (length(trim(relative_path)) > 0) UNIQUE,
mime_type TEXT NOT NULL CHECK (length(trim(mime_type)) > 0),
byte_size INTEGER NOT NULL CHECK (byte_size >= 0),
width_px INTEGER CHECK (width_px > 0),
height_px INTEGER CHECK (height_px > 0),
duration_ms INTEGER CHECK (duration_ms >= 0),
created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
CHECK ((width_px IS NULL) = (height_px IS NULL))
```

## `asset_folders`

```sql
id TEXT PRIMARY KEY NOT NULL,
parent_id TEXT REFERENCES asset_folders(id) ON DELETE RESTRICT,
name TEXT NOT NULL CHECK (length(trim(name)) > 0),
created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
CHECK (parent_id IS NULL OR parent_id <> id)
```

## `assets`

```sql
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
```

## `asset_tags`

```sql
asset_id TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
tag TEXT NOT NULL CHECK (length(trim(tag)) > 0),
PRIMARY KEY (asset_id, tag)
```

## `asset_categories`

```sql
asset_id TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
category TEXT NOT NULL CHECK (category IN ('map','illustration','portrait','token','music','ambience','environment','effect','document','reveal','other')),
PRIMARY KEY (asset_id, category)
```

## `campaigns`

```sql
id TEXT PRIMARY KEY NOT NULL,
name TEXT NOT NULL CHECK (length(trim(name)) > 0),
description TEXT NOT NULL DEFAULT '',
cover_asset_id TEXT REFERENCES assets(id) ON DELETE RESTRICT,
ruleset_id TEXT REFERENCES rulesets(id),
notes TEXT NOT NULL DEFAULT '',
archived INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0,1)),
created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0)
```

## `sessions`

```sql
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
```

## `characters`

```sql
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
```

## `creature_templates`

```sql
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
```

## `maps`

```sql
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
```

## `audio_presets`

```sql
id TEXT PRIMARY KEY NOT NULL,
campaign_id TEXT NOT NULL,
name TEXT NOT NULL CHECK (length(trim(name)) > 0),
created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
UNIQUE (campaign_id, id),
FOREIGN KEY (campaign_id) REFERENCES campaigns (id) ON DELETE RESTRICT
```

## `audio_preset_tracks`

```sql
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
```

## `playlists`

```sql
id TEXT PRIMARY KEY NOT NULL,
campaign_id TEXT NOT NULL,
name TEXT NOT NULL CHECK (length(trim(name)) > 0),
mode TEXT NOT NULL DEFAULT 'sequential' CHECK (mode IN ('sequential','repeat_all','repeat_one','shuffle')),
created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
UNIQUE (campaign_id, id),
FOREIGN KEY (campaign_id) REFERENCES campaigns (id) ON DELETE RESTRICT
```

## `playlist_items`

```sql
id TEXT PRIMARY KEY NOT NULL,
campaign_id TEXT NOT NULL,
playlist_id TEXT NOT NULL,
asset_id TEXT NOT NULL REFERENCES assets(id),
sort_order INTEGER NOT NULL CHECK (sort_order >= 0),
FOREIGN KEY (campaign_id, playlist_id) REFERENCES playlists (campaign_id, id) ON DELETE CASCADE,
UNIQUE (playlist_id, sort_order)
```

## `soundboard_buttons`

```sql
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
```

## `reveal_definitions`

```sql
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
```

## `reveal_groups`

```sql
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
```

## `reveal_group_items`

```sql
id TEXT PRIMARY KEY NOT NULL,
campaign_id TEXT NOT NULL,
group_id TEXT NOT NULL,
definition_id TEXT NOT NULL,
sort_order INTEGER NOT NULL CHECK (sort_order >= 0),
overrides_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(overrides_json) AND json_type(overrides_json) = 'object'),
FOREIGN KEY (campaign_id, group_id) REFERENCES reveal_groups (campaign_id, id) ON DELETE CASCADE,
FOREIGN KEY (campaign_id, definition_id) REFERENCES reveal_definitions (campaign_id, id) ON DELETE RESTRICT,
UNIQUE (group_id, sort_order)
```

## `encounter_templates`

```sql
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
```

## `encounter_members`

```sql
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
```

## `scene_templates`

```sql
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
```

## `scene_template_tokens`

```sql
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
```

## `scene_template_fog`

```sql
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
```

## `scene_template_reveals`

```sql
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
```

## `session_scenes`

```sql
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
```

## `session_scene_reveals`

```sql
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
```

## `map_instances`

```sql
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
```

## `fog_operations`

```sql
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
```

## `tokens`

```sql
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
```

## `map_annotations`

```sql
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
```

## `combats`

```sql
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
```

## `combat_participants`

```sql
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
```

## `combat_conditions`

```sql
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
```

## `combat_concentrations`

```sql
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
```

## `combat_history`

```sql
id TEXT PRIMARY KEY NOT NULL,
campaign_id TEXT NOT NULL,
session_id TEXT NOT NULL,
combat_id TEXT NOT NULL,
participant_id TEXT,
kind TEXT NOT NULL CHECK (length(trim(kind)) > 0),
payload_json TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(payload_json) AND json_type(payload_json) = 'object'),
created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
FOREIGN KEY (campaign_id, session_id, combat_id) REFERENCES combats (campaign_id, session_id, id) ON DELETE CASCADE
```

## `reveal_instances`

```sql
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
```

## `reveal_discoveries`

```sql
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
```

## `session_state`

```sql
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
```

## `session_audio_tracks`

```sql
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
```

## `journal_notes`

```sql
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
```

## `app_settings`

```sql
key TEXT PRIMARY KEY NOT NULL,
value_json TEXT NOT NULL CHECK (json_valid(value_json)),
updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0)
```

## `backup_records`

```sql
id TEXT PRIMARY KEY NOT NULL,
relative_path TEXT NOT NULL CHECK (length(trim(relative_path)) > 0) UNIQUE,
schema_version TEXT NOT NULL CHECK (length(trim(schema_version)) > 0),
kind TEXT NOT NULL CHECK (kind IN ('manual','periodic','pre_migration','session_start','session_end')),
byte_size INTEGER CHECK (byte_size >= 0),
created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0)
```
