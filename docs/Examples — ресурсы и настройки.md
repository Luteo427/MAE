# Ресурсы и настройки Examples

[[08 Анатомия Examples]] · [[05 Банки и локализация]]

## Банки

| Объект | Прямые назначения и таблицы |
|---|---|
| Dialogue | — sourceDirectory=AudioTable/Dialogue, isLocalized=true |
| Haptics | Haptics/box_open, Haptics/car_engine, Haptics/knapsack_open, Haptics/pool_ball, Haptics/rain_under_umbrella, Haptics/servo, Haptics/shotgun_m1014_fire, Haptics/shotgun_m1014_prime_in, Haptics/shotgun_m1014_prime_out |
| Master | — |
| Music | Music/Level 01, Music/Level 02, Music/Level 03, Music/Radio Station |
| SFX | Ambience/City, Ambience/Country, Ambience/Forest, Character/Dialogue, Character/Door Close, Character/Door Open, Character/Enemy Footsteps, Character/Health, Character/Player Footsteps, Character/Radio Dialogue, Interactables/Barrel Roll, Interactables/Wooden Collision, UI/Cancel, UI/Okay, Weapons/Explosion, Weapons/Machine Gun, Weapons/Pistol |
| VO | VO/Main Menu, VO/Welcome |
| Vehicles | Vehicles/Car Engine, Vehicles/Ride-on Mower |

## Групповые шины

| Объект | Выход |
|---|---|
| Ambience | SFX |
| Character | SFX |
| Explosions | SFX |
| Music | Master Bus |
| Objects | SFX |
| SFX | Master Bus |
| UI | Master Bus |
| VO | Master Bus |
| Vehicles | SFX |
| Weapons | SFX |

## Возвраты

| Объект | Выход |
|---|---|
| Reverb | SFX |

## VCA

| Объект | Назначения |
|---|---|
| Environment | Ambience, Explosions, Objects, Vehicles · входы событий: — |
| Equipment | — · входы событий: Weapons/Pistol, Weapons/Explosion, Weapons/Machine Gun |
| Player | Equipment · входы событий: Character/Dialogue, Character/Player Footsteps |

## Снимки

| Объект | Данные XML |
|---|---|
| Cave Reverb | Свойства в области действия: 13 |
| Health Low | Свойства в области действия: 3 |
| Pause | Свойства в области действия: 54 |
| Sewer Reverb | Свойства в области действия: 13 |
| Slow-Motion | Свойства в области действия: 1 |

## Пресеты параметров

| Объект | Данные XML |
|---|---|
| Music/Area | GameParameter maximum=80, initialValue=0, isExposedRecursively=false |
| Weapons/Auto-Stop | GameParameter initialValue=0 |
| Ambience/Cover | GameParameter initialValue=0 |
| Weapons/Distance | GameParameter parameterType=3, maximum=100, isHeld=true, initialValue=0, isExposedRecursively=false |
| Ambience/City/Event Orientation | GameParameter parameterType=7, minimum=-180, maximum=180, initialValue=0, isExposedRecursively=false |
| Music/Radio/Freq | GameParameter maximum=3, initialValue=0 |
| Character/Health | GameParameter maximum=100, initialValue=100 |
| Ambience/Hour | GameParameter parameterType=2, maximum=4, enumerationLabels=Night, Morning, Noon, Evening, initialValue=0, isExposedRecursively=false |
| Music/Intensity | GameParameter parameterType=1, maximum=5, initialValue=0, isExposedRecursively=false |
| Vehicles/Load | GameParameter minimum=-1, isExposedRecursively=false |
| Music/Progression | GameParameter parameterType=2, maximum=2, enumerationLabels=Intro, Main, initialValue=0, isExposedRecursively=false |
| Vehicles/Ride-on Mower/RPM | GameParameter maximum=2000, isExposedRecursively=false |
| Vehicles/Car Engine/RPM | GameParameter maximum=10000, isExposedRecursively=false |
| Ambience/Rain | GameParameter initialValue=0 |
| Weapons/Size | GameParameter maximum=3, isHeld=true, initialValue=0, isExposedRecursively=false |
| Music/Radio/Spatializer | GameParameter maximum=2, initialValue=0 |
| Interactables/Speed | GameParameter maximum=8, initialValue=0 |
| Music/Stinger | GameParameter initialValue=0, velocity=-4 |
| Character/Surface | GameParameter parameterType=2, maximum=3, enumerationLabels=Carpet, Grass, Wood Floor, isHeld=true, initialValue=0, isExposedRecursively=false |
| Ambience/City/Traffic | GameParameter initialValue=0 |
| Character/VO Sidechain | GameParameter initialValue=0, isExposedRecursively=false |
| Ambience/City/Walla | GameParameter initialValue=0 |
| Ambience/Wind | GameParameter initialValue=0 |

## Платформы

| Объект | Данные XML |
|---|---|
| Desktop | hardwareType=0, subDirectory=Desktop, speakerFormat=5 |
| HTML5 | hardwareType=0, subDirectory=HTML5, speakerFormat=1 |

## Локали

| Объект | Данные XML |
|---|---|
| Chinese | localeCode=CN |
| English | localeCode=EN |
| Japanese | localeCode=JP |

## Таблицы речи

Файлы соответствий из исходного пакета. В каждой локали один и тот же игровой ключ можно связать со своей записью.

`AudioTable/Dialogue/CN/keys.txt`

```text
welcome,cn_welcome.ogg

main menu,cn_main_menu.ogg

goodbye,cn_goodbye.ogg
```

`AudioTable/Dialogue/EN/keys.txt`

```text
welcome,en_welcome.ogg

main menu,en_main_menu.ogg

goodbye,en_goodbye.ogg
```

`AudioTable/Dialogue/JP/keys.txt`

```text
welcome,jp_welcome.ogg

main menu,jp_main_menu.ogg

goodbye,jp_goodbye.ogg
```

## Аудиофайлы

| Исходный материал в Assets | Каналы | Частота, кГц | Длина, с |
|---|---:|---:|---:|
| `Ambience/City/ambience_city_traffic_horn_1.ogg` | 1 | 48.00 | 0.614 |
| `Ambience/City/ambience_city_traffic_horn_2.ogg` | 1 | 48.00 | 1.000 |
| `Ambience/City/ambience_city_traffic_horn_3.ogg` | 1 | 48.00 | 2.181 |
| `Ambience/City/ambience_city_traffic_horn_4.ogg` | 1 | 48.00 | 1.496 |
| `Ambience/City/ambience_city_traffic_horn_5.ogg` | 1 | 48.00 | 8.708 |
| `Ambience/City/ambience_city_traffic_pad.ogg` | 2 | 48.00 | 62.500 |
| `Ambience/City/ambience_city_traffic_passing_1.ogg` | 1 | 48.00 | 6.000 |
| `Ambience/City/ambience_city_traffic_passing_2.ogg` | 1 | 48.00 | 9.000 |
| `Ambience/City/ambience_city_traffic_passing_3.ogg` | 1 | 48.00 | 10.000 |
| `Ambience/City/ambience_city_traffic_passing_4.ogg` | 1 | 48.00 | 9.500 |
| `Ambience/City/ambience_city_traffic_passing_5.ogg` | 1 | 48.00 | 8.338 |
| `Ambience/City/ambience_city_traffic_passing_6.ogg` | 1 | 48.00 | 7.711 |
| `Ambience/City/ambience_city_traffic_passing_7.ogg` | 1 | 48.00 | 7.000 |
| `Ambience/City/ambience_city_traffic_siren.ogg` | 1 | 48.00 | 8.000 |
| `Ambience/City/ambience_city_traffic_train_1.ogg` | 1 | 48.00 | 9.500 |
| `Ambience/City/ambience_city_traffic_train_2.ogg` | 1 | 48.00 | 9.500 |
| `Ambience/City/ambience_city_walla_chatter_1.ogg` | 1 | 48.00 | 1.027 |
| `Ambience/City/ambience_city_walla_chatter_10.ogg` | 1 | 48.00 | 3.906 |
| `Ambience/City/ambience_city_walla_chatter_11.ogg` | 1 | 48.00 | 2.254 |
| `Ambience/City/ambience_city_walla_chatter_12.ogg` | 1 | 48.00 | 5.203 |
| `Ambience/City/ambience_city_walla_chatter_13.ogg` | 1 | 48.00 | 1.423 |
| `Ambience/City/ambience_city_walla_chatter_14.ogg` | 1 | 48.00 | 1.300 |
| `Ambience/City/ambience_city_walla_chatter_15.ogg` | 1 | 48.00 | 1.515 |
| `Ambience/City/ambience_city_walla_chatter_16.ogg` | 1 | 48.00 | 1.712 |
| `Ambience/City/ambience_city_walla_chatter_17.ogg` | 1 | 48.00 | 2.451 |
| `Ambience/City/ambience_city_walla_chatter_2.ogg` | 1 | 48.00 | 4.102 |
| `Ambience/City/ambience_city_walla_chatter_3.ogg` | 1 | 48.00 | 1.300 |
| `Ambience/City/ambience_city_walla_chatter_4.ogg` | 1 | 48.00 | 2.180 |
| `Ambience/City/ambience_city_walla_chatter_5.ogg` | 1 | 48.00 | 0.957 |
| `Ambience/City/ambience_city_walla_chatter_6.ogg` | 1 | 48.00 | 0.681 |
| `Ambience/City/ambience_city_walla_chatter_7.ogg` | 1 | 48.00 | 0.877 |
| `Ambience/City/ambience_city_walla_chatter_8.ogg` | 1 | 48.00 | 3.109 |
| `Ambience/City/ambience_city_walla_chatter_9.ogg` | 1 | 48.00 | 4.816 |
| `Ambience/City/ambience_city_walla_pad.ogg` | 2 | 48.00 | 50.000 |
| `Ambience/Forest/amb_forest_rain_drop_1.ogg` | 2 | 44.10 | 0.160 |
| `Ambience/Forest/amb_forest_rain_drop_2.ogg` | 2 | 44.10 | 0.160 |
| `Ambience/Forest/amb_forest_rain_drop_3.ogg` | 2 | 44.10 | 0.160 |
| `Ambience/Forest/amb_forest_rain_drop_4.ogg` | 2 | 44.10 | 0.160 |
| `Ambience/Forest/amb_forest_rain_drop_5.ogg` | 2 | 44.10 | 0.160 |
| `Ambience/Forest/amb_forest_rain_drop_6.ogg` | 2 | 44.10 | 0.160 |
| `Ambience/Forest/amb_forest_rain_drop_7.ogg` | 2 | 44.10 | 0.160 |
| `Ambience/Forest/amb_forest_rain_drop_8.ogg` | 2 | 44.10 | 0.160 |
| `Ambience/Forest/amb_forest_rain_drop_9.ogg` | 2 | 44.10 | 0.160 |
| `Ambience/Forest/amb_forest_rain_outside_big.ogg` | 2 | 48.00 | 37.500 |
| `Ambience/Forest/amb_forest_rain_outside_medium.ogg` | 2 | 48.00 | 37.500 |
| `Ambience/Forest/amb_forest_rain_outside_small.ogg` | 2 | 48.00 | 37.500 |
| `Ambience/Forest/amb_forest_thunderstorm_01.ogg` | 2 | 48.00 | 10.854 |
| `Ambience/Forest/amb_forest_thunderstorm_02.ogg` | 2 | 48.00 | 15.392 |
| `Ambience/Forest/amb_forest_thunderstorm_03.ogg` | 2 | 48.00 | 8.196 |
| `Ambience/Forest/amb_forest_wind.ogg` | 2 | 48.00 | 12.000 |
| `Ambience/Forest/amb_forest_wind_strong.ogg` | 2 | 48.00 | 12.000 |
| `Ambience/amb_evening_loop.ogg` | 6 | 48.00 | 67.019 |
| `Ambience/amb_morning_loop.ogg` | 6 | 48.00 | 97.775 |
| `Ambience/amb_night_loop.ogg` | 6 | 48.00 | 99.927 |
| `Ambience/amb_noon_loop.ogg` | 6 | 48.00 | 62.734 |
| `Ambience/birds/amb_bird_call_01.ogg` | 1 | 48.00 | 3.000 |
| `Ambience/birds/amb_bird_call_02.ogg` | 1 | 48.00 | 2.158 |
| `Ambience/birds/amb_bird_call_03.ogg` | 1 | 48.00 | 2.627 |
| `Ambience/birds/amb_bird_call_04.ogg` | 1 | 48.00 | 2.600 |
| `Ambience/birds/amb_bird_call_05.ogg` | 1 | 48.00 | 3.081 |
| `Character/Footsteps/footsteps_enemy_01.ogg` | 1 | 48.00 | 0.147 |
| `Character/Footsteps/footsteps_enemy_02.ogg` | 1 | 48.00 | 0.147 |
| `Character/Footsteps/footsteps_enemy_03.ogg` | 1 | 48.00 | 0.147 |
| `Character/Footsteps/footsteps_player_carpet_01.ogg` | 1 | 48.00 | 0.500 |
| `Character/Footsteps/footsteps_player_carpet_02.ogg` | 1 | 48.00 | 0.501 |
| `Character/Footsteps/footsteps_player_carpet_03.ogg` | 1 | 48.00 | 0.500 |
| `Character/Footsteps/footsteps_player_grass_01.ogg` | 1 | 48.00 | 0.500 |
| `Character/Footsteps/footsteps_player_grass_02.ogg` | 1 | 48.00 | 0.500 |
| `Character/Footsteps/footsteps_player_grass_03.ogg` | 1 | 48.00 | 0.501 |
| `Character/Footsteps/footsteps_player_wood_01.ogg` | 1 | 48.00 | 0.501 |
| `Character/Footsteps/footsteps_player_wood_02.ogg` | 1 | 48.00 | 0.500 |
| `Character/Footsteps/footsteps_player_wood_03.ogg` | 1 | 48.00 | 0.500 |
| `Character/Footsteps/footsteps_player_wood_04.ogg` | 1 | 48.00 | 0.492 |
| `Character/Hand Foley/Door/foley_door_close_01.ogg` | 1 | 48.00 | 0.635 |
| `Character/Hand Foley/Door/foley_door_close_02.ogg` | 1 | 48.00 | 0.573 |
| `Character/Hand Foley/Door/foley_door_close_03.ogg` | 1 | 48.00 | 0.653 |
| `Character/Hand Foley/Door/foley_door_open_01.ogg` | 1 | 48.00 | 1.275 |
| `Character/Hand Foley/Door/foley_door_open_02.ogg` | 1 | 48.00 | 0.773 |
| `Character/Hand Foley/Door/foley_door_open_03.ogg` | 1 | 48.00 | 1.033 |
| `Character/Hand Foley/Door/foley_door_open_04.ogg` | 1 | 48.00 | 0.722 |
| `Character/Radio/placeholder_640166_main_meco.ogg` | 2 | 44.10 | 3.161 |
| `Character/heartbeat.ogg` | 2 | 44.10 | 7.992 |
| `Character/noise_short.ogg` | 1 | 48.00 | 3.000 |
| `Haptics/box_open.ogg` | 1 | 48.00 | 1.163 |
| `Haptics/car_engine.ogg` | 1 | 48.00 | 10.599 |
| `Haptics/knapsack_open.ogg` | 1 | 48.00 | 1.489 |
| `Haptics/pool_ball.ogg` | 2 | 48.00 | 1.048 |
| `Haptics/rain_under_umbrella.ogg` | 1 | 44.10 | 8.000 |
| `Haptics/servo.ogg` | 1 | 48.00 | 4.075 |
| `Haptics/shotgun_m1014_fire.ogg` | 2 | 44.10 | 3.168 |
| `Haptics/shotgun_m1014_prime_in.ogg` | 1 | 44.10 | 0.280 |
| `Haptics/shotgun_m1014_prime_out.ogg` | 1 | 44.10 | 0.363 |
| `Interactables/barrel_rolling_loop.ogg` | 1 | 44.10 | 6.416 |
| `Interactables/wooden_collision_1_dry_dull.ogg` | 2 | 44.10 | 0.664 |
| `Interactables/wooden_collision_2_dry_dull.ogg` | 2 | 44.10 | 0.664 |
| `Interactables/wooden_collision_3_dry_dull.ogg` | 2 | 44.10 | 0.470 |
| `Interactables/wooden_collision_small_dry_dull.ogg` | 2 | 44.10 | 0.477 |
| `Music/music_lvl_01_bleep_a.ogg` | 2 | 48.00 | 9.057 |
| `Music/music_lvl_01_bleep_c.ogg` | 2 | 48.00 | 9.057 |
| `Music/music_lvl_01_drone_loop.ogg` | 2 | 48.00 | 9.057 |
| `Music/music_lvl_01_pad_chords.ogg` | 2 | 48.00 | 36.226 |
| `Music/music_lvl_02_electronic_layer_01.ogg` | 2 | 44.10 | 56.889 |
| `Music/music_lvl_02_electronic_layer_02.ogg` | 2 | 44.10 | 56.889 |
| `Music/music_lvl_02_electronic_layer_03.ogg` | 2 | 44.10 | 56.889 |
| `Music/music_lvl_02_electronic_layer_04.ogg` | 2 | 44.10 | 56.889 |
| `Music/music_lvl_02_orchestra_layer_01.ogg` | 2 | 44.10 | 56.889 |
| `Music/music_lvl_02_orchestra_layer_02.ogg` | 2 | 44.10 | 56.889 |
| `Music/music_lvl_02_orchestra_layer_03.ogg` | 2 | 44.10 | 56.889 |
| `Music/music_lvl_02_orchestra_layer_04.ogg` | 2 | 44.10 | 56.889 |
| `Music/music_lvl_03_doma_east_theme_bpm_140.ogg` | 2 | 44.10 | 150.857 |
| `Music/music_lvl_03_east_high_pre_rest_re.ogg` | 2 | 44.10 | 3.429 |
| `Music/music_lvl_03_east_low_mid_re.ogg` | 2 | 44.10 | 3.429 |
| `Music/music_lvl_03_east_mid_high_re.ogg` | 2 | 44.10 | 3.429 |
| `Music/music_lvl_03_east_pre_rest_re.ogg` | 2 | 44.10 | 3.429 |
| `Music/music_lvl_03_east_rest_low_re.ogg` | 2 | 44.10 | 3.429 |
| `Music/music_lvl_03_sting_high_01.ogg` | 2 | 44.10 | 2.211 |
| `Music/music_lvl_03_sting_high_02.ogg` | 2 | 44.10 | 3.429 |
| `Music/music_radio_station_hiphop_loop.ogg` | 2 | 44.10 | 41.958 |
| `Music/music_radio_station_lofi_loop.ogg` | 2 | 44.10 | 21.573 |
| `Music/music_radio_station_rock_loop.ogg` | 2 | 44.10 | 32.000 |
| `UI/ui_cancel.ogg` | 2 | 48.00 | 1.026 |
| `UI/ui_okay.ogg` | 2 | 48.00 | 0.918 |
| `VO/English/vo_en_main_menu.ogg` | 1 | 48.00 | 1.859 |
| `VO/English/vo_en_welcome.ogg` | 1 | 48.00 | 2.183 |
| `Vehicles/Basic Engine/veh_lawnmower_0879_on_exh.ogg` | 1 | 48.00 | 0.917 |
| `Vehicles/Basic Engine/veh_lawnmower_0945_off_exh.ogg` | 1 | 48.00 | 1.117 |
| `Vehicles/Basic Engine/veh_lawnmower_1121_on_exh.ogg` | 1 | 48.00 | 0.902 |
| `Vehicles/Basic Engine/veh_lawnmower_1406_off_exh.ogg` | 1 | 48.00 | 1.213 |
| `Vehicles/Basic Engine/veh_lawnmower_1604_on_exh.ogg` | 1 | 48.00 | 1.416 |
| `Vehicles/Basic Engine/veh_lawnmower_1648_off_exh.ogg` | 1 | 48.00 | 0.910 |
| `Vehicles/Basic Engine/veh_lawnmower_idle_exh.ogg` | 1 | 48.00 | 2.836 |
| `Vehicles/Car Engine/veh_car_engine_190E_01104.ogg` | 1 | 48.00 | 2.981 |
| `Vehicles/Car Engine/veh_car_engine_190E_01560.ogg` | 1 | 48.00 | 1.039 |
| `Vehicles/Car Engine/veh_car_engine_190E_01999.ogg` | 1 | 48.00 | 1.022 |
| `Vehicles/Car Engine/veh_car_engine_190E_02549.ogg` | 1 | 48.00 | 1.079 |
| `Vehicles/Car Engine/veh_car_engine_190E_02900.ogg` | 1 | 48.00 | 1.211 |
| `Vehicles/Car Engine/veh_car_engine_190E_03472.ogg` | 1 | 48.00 | 1.056 |
| `Vehicles/Car Engine/veh_car_engine_190E_03845.ogg` | 1 | 48.00 | 1.077 |
| `Vehicles/Car Engine/veh_car_engine_190E_04329.ogg` | 1 | 48.00 | 1.091 |
| `Vehicles/Car Engine/veh_car_engine_190E_04812.ogg` | 1 | 48.00 | 1.036 |
| `Vehicles/Car Engine/veh_car_engine_190E_05845.ogg` | 1 | 48.00 | 0.985 |
| `Vehicles/Car Engine/veh_car_engine_190E_06262.ogg` | 1 | 48.00 | 1.070 |
| `Vehicles/Car Engine/veh_car_engine_190E_06723.ogg` | 1 | 48.00 | 0.514 |
| `Weapons/Bullet Casings/weapons_bullet_casing_01.ogg` | 1 | 44.10 | 1.149 |
| `Weapons/Bullet Casings/weapons_bullet_casing_02.ogg` | 1 | 44.10 | 0.840 |
| `Weapons/Bullet Casings/weapons_bullet_casing_03.ogg` | 1 | 44.10 | 0.829 |
| `Weapons/Bullet Casings/weapons_bullet_casing_04.ogg` | 1 | 44.10 | 0.724 |
| `Weapons/Explosion/weapons_explosion_debris_large.ogg` | 2 | 44.10 | 3.010 |
| `Weapons/Explosion/weapons_explosion_debris_medium.ogg` | 2 | 44.10 | 2.109 |
| `Weapons/Explosion/weapons_explosion_debris_small.ogg` | 2 | 44.10 | 1.775 |
| `Weapons/Explosion/weapons_explosion_distant.ogg` | 2 | 44.10 | 1.170 |
| `Weapons/Explosion/weapons_explosion_large.ogg` | 2 | 44.10 | 1.723 |
| `Weapons/Explosion/weapons_explosion_medium.ogg` | 2 | 44.10 | 1.310 |
| `Weapons/Explosion/weapons_explosion_small.ogg` | 2 | 44.10 | 0.992 |
| `Weapons/M4/weapons_m4_auto_01.ogg` | 1 | 48.00 | 0.084 |
| `Weapons/M4/weapons_m4_auto_02.ogg` | 1 | 48.00 | 0.083 |
| `Weapons/M4/weapons_m4_auto_03.ogg` | 1 | 48.00 | 0.082 |
| `Weapons/M4/weapons_m4_head_01.ogg` | 1 | 48.00 | 0.034 |
| `Weapons/M4/weapons_m4_head_02.ogg` | 1 | 48.00 | 0.034 |
| `Weapons/M4/weapons_m4_tail_01.ogg` | 1 | 48.00 | 0.300 |
| `Weapons/M4/weapons_m4_tail_02.ogg` | 1 | 48.00 | 0.300 |

## Каталоги метаданных

Число XML-документов по разделу архива. Один документ может содержать много связанных объектов.

- `Metadata/Asset` — 23
- `Metadata/AudioFile` — 161
- `Metadata/Bank` — 7
- `Metadata/BankFolder` — 1
- `Metadata/DataFile` — 9
- `Metadata/EffectPreset` — 2
- `Metadata/EffectPresetFolder` — 1
- `Metadata/EncodingSetting` — 2
- `Metadata/Event` — 34
- `Metadata/EventFolder` — 10
- `Metadata/Group` — 10
- `Metadata/Locale` — 3
- `Metadata/Master.xml` — 1
- `Metadata/Mixer.xml` — 1
- `Metadata/ParameterPreset` — 23
- `Metadata/ParameterPresetFolder` — 11
- `Metadata/Platform` — 2
- `Metadata/ProfilerFolder` — 1
- `Metadata/Return` — 1
- `Metadata/SandboxFolder` — 1
- `Metadata/Snapshot` — 5
- `Metadata/SnapshotGroup` — 2
- `Metadata/Tags.xml` — 1
- `Metadata/VCA` — 3
- `Metadata/Workspace.xml` — 1
