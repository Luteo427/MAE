# Examples — Character

[[08 Анатомия Examples]] · [[02 События и инструменты]]

## Dialogue

Путь `event:/Character/Dialogue` · GUID `{9aa2ecc5-ea4b-4ebe-85c3-054b11b21dcd}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Character → SFX → Master Bus |
| Дорожки | Dialogue |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: —.

Состав документа по классам объектов: Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 1, EventMixerMaster × 1, GroupTrack × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 3, MixerBusFader × 3, MixerBusPanner × 3, MixerInput × 1, ProgrammerSound × 1, ProxyEffect × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (21)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Dialogue · outputFormat = 2 | folder → Character · tags → MasterTagFolder / async, MasterTagFolder / programmer-instrument, MasterTagFolder / spatializer · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack · timeline → №8 Timeline · banks → SFX |
> | 2 | EventMixer | — | masterBus → №9 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №9 EventMixerMaster |
> | 4 | MixerInput | — | masters → Player · effectChain → №10 MixerBusEffectChain · panner → №11 MixerBusPanner · output → Character |
> | 5 | EventAutomatableProperties | priority = 3 | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №12 ProgrammerSound · mixerGroup → №13 Dialogue |
> | 8 | Timeline | — | modules → №12 ProgrammerSound |
> | 9 | EventMixerMaster | — | effectChain → №14 MixerBusEffectChain · panner → №15 MixerBusPanner · mixer → №2 EventMixer |
> | 10 | MixerBusEffectChain | — | effects → №16 MixerBusFader |
> | 11 | MixerBusPanner | — | — |
> | 12 | ProgrammerSound | isAsync = true | placeholder → {77ec3f05-d9fc-41af-8644-c371efdb068c} |
> | 13 | EventMixerGroup | name = Dialogue | effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · output → №9 EventMixerMaster |
> | 14 | MixerBusEffectChain | — | effects → №19 MixerBusFader, №20 ProxyEffect |
> | 15 | MixerBusPanner | — | — |
> | 16 | MixerBusFader | — | — |
> | 17 | MixerBusEffectChain | — | effects → №21 MixerBusFader |
> | 18 | MixerBusPanner | — | — |
> | 19 | MixerBusFader | — | — |
> | 20 | ProxyEffect | inputFormat = 0 | preset → FMOD Spatializer |
> | 21 | MixerBusFader | — | — |

## Door Close

Путь `event:/Character/Door Close` · GUID `{43108f44-285c-4877-a785-4ae97ed0fb3d}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Character → SFX → Master Bus |
| Дорожки | Door - Close |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Character/Hand Foley/Door/foley_door_close_01.ogg`, `Character/Hand Foley/Door/foley_door_close_02.ogg`, `Character/Hand Foley/Door/foley_door_close_03.ogg`.

Состав документа по классам объектов: Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 1, EventMixerMaster × 1, GroupTrack × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 3, MixerBusFader × 3, MixerBusPanner × 3, MixerInput × 1, MultiSound × 1, ProxyEffect × 2, RandomizerModulator × 2, SingleSound × 3, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (27)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Door Close · outputFormat = 2 | folder → Character · tags → MasterTagFolder / async, MasterTagFolder / multi-instrument, MasterTagFolder / one-shot, MasterTagFolder / random-modulator, MasterTagFolder / send, MasterTagFolder / spatializer · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack · timeline → №8 Timeline · banks → SFX |
> | 2 | EventMixer | — | masterBus → №9 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №9 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №10 MixerBusEffectChain · panner → №11 MixerBusPanner · output → Character |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №12 MultiSound · mixerGroup → №13 Door - Close |
> | 8 | Timeline | — | modules → №12 MultiSound |
> | 9 | EventMixerMaster | — | effectChain → №14 MixerBusEffectChain · panner → №15 MixerBusPanner · mixer → №2 EventMixer |
> | 10 | MixerBusEffectChain | — | effects → №16 MixerBusFader |
> | 11 | MixerBusPanner | — | — |
> | 12 | MultiSound | isAsync = true · length = 0.65345799999999998 · voiceStealing = 3 | modulators → №17 RandomizerModulator, №18 RandomizerModulator · sounds → №19 SingleSound, №20 SingleSound, №21 SingleSound |
> | 13 | EventMixerGroup | name = Door - Close | effectChain → №22 MixerBusEffectChain · panner → №23 MixerBusPanner · output → №9 EventMixerMaster |
> | 14 | MixerBusEffectChain | — | effects → №24 MixerBusFader, №25 ProxyEffect, №26 ProxyEffect |
> | 15 | MixerBusPanner | — | — |
> | 16 | MixerBusFader | — | — |
> | 17 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 6.25 | — |
> | 18 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 2 | — |
> | 19 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Hand Foley/Door/foley_door_close_01.ogg |
> | 20 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Hand Foley/Door/foley_door_close_02.ogg |
> | 21 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Hand Foley/Door/foley_door_close_03.ogg |
> | 22 | MixerBusEffectChain | — | effects → №27 MixerBusFader |
> | 23 | MixerBusPanner | — | — |
> | 24 | MixerBusFader | — | — |
> | 25 | ProxyEffect | inputFormat = 0 | preset → FMOD Spatializer |
> | 26 | ProxyEffect | inputFormat = 2 | preset → Reverb Send |
> | 27 | MixerBusFader | — | — |

## Door Open

Путь `event:/Character/Door Open` · GUID `{62855218-a8f3-470f-ab7a-8af8f7df77bb}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Character → SFX → Master Bus |
| Дорожки | Door - Open |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Character/Hand Foley/Door/foley_door_open_01.ogg`, `Character/Hand Foley/Door/foley_door_open_02.ogg`, `Character/Hand Foley/Door/foley_door_open_03.ogg`, `Character/Hand Foley/Door/foley_door_open_04.ogg`.

Состав документа по классам объектов: Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 1, EventMixerMaster × 1, GroupTrack × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 3, MixerBusFader × 3, MixerBusPanner × 3, MixerInput × 1, MultiSound × 1, ProxyEffect × 2, RandomizerModulator × 2, SingleSound × 4, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (28)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Door Open · outputFormat = 2 | folder → Character · tags → MasterTagFolder / async, MasterTagFolder / multi-instrument, MasterTagFolder / one-shot, MasterTagFolder / random-modulator, MasterTagFolder / send, MasterTagFolder / spatializer · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack · timeline → №8 Timeline · banks → SFX |
> | 2 | EventMixer | — | masterBus → №9 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №9 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №10 MixerBusEffectChain · panner → №11 MixerBusPanner · output → Character |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №12 MultiSound · mixerGroup → №13 Door - Open |
> | 8 | Timeline | — | modules → №12 MultiSound |
> | 9 | EventMixerMaster | — | effectChain → №14 MixerBusEffectChain · panner → №15 MixerBusPanner · mixer → №2 EventMixer |
> | 10 | MixerBusEffectChain | — | effects → №16 MixerBusFader |
> | 11 | MixerBusPanner | — | — |
> | 12 | MultiSound | isAsync = true · length = 1.2746900000000001 · voiceStealing = 3 | modulators → №17 RandomizerModulator, №18 RandomizerModulator · sounds → №19 SingleSound, №20 SingleSound, №21 SingleSound, №22 SingleSound |
> | 13 | EventMixerGroup | name = Door - Open | effectChain → №23 MixerBusEffectChain · panner → №24 MixerBusPanner · output → №9 EventMixerMaster |
> | 14 | MixerBusEffectChain | — | effects → №25 MixerBusFader, №26 ProxyEffect, №27 ProxyEffect |
> | 15 | MixerBusPanner | — | — |
> | 16 | MixerBusFader | — | — |
> | 17 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 6.25 | — |
> | 18 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 2 | — |
> | 19 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Hand Foley/Door/foley_door_open_01.ogg |
> | 20 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Hand Foley/Door/foley_door_open_02.ogg |
> | 21 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Hand Foley/Door/foley_door_open_03.ogg |
> | 22 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Hand Foley/Door/foley_door_open_04.ogg |
> | 23 | MixerBusEffectChain | — | effects → №28 MixerBusFader |
> | 24 | MixerBusPanner | — | — |
> | 25 | MixerBusFader | — | — |
> | 26 | ProxyEffect | inputFormat = 0 | preset → FMOD Spatializer |
> | 27 | ProxyEffect | inputFormat = 2 | preset → Reverb Send |
> | 28 | MixerBusFader | — | — |

## Enemy Footsteps

Путь `event:/Character/Enemy Footsteps` · GUID `{14b5293f-f69e-48e5-a7ae-ce02710ca3d9}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Character → SFX → Master Bus |
| Дорожки | Footstep |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Character/Footsteps/footsteps_enemy_01.ogg`, `Character/Footsteps/footsteps_enemy_02.ogg`, `Character/Footsteps/footsteps_enemy_03.ogg`.

Состав документа по классам объектов: Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 1, EventMixerMaster × 1, GroupTrack × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 3, MixerBusFader × 3, MixerBusPanner × 3, MixerInput × 1, MultiSound × 1, ProxyEffect × 2, RandomizerModulator × 1, SingleSound × 3, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (26)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Enemy Footsteps · outputFormat = 2 | folder → Character · tags → MasterTagFolder / async, MasterTagFolder / multi-instrument, MasterTagFolder / one-shot, MasterTagFolder / random-modulator, MasterTagFolder / send, MasterTagFolder / spatializer · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack · timeline → №8 Timeline · banks → SFX |
> | 2 | EventMixer | — | masterBus → №9 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №9 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №10 MixerBusEffectChain · panner → №11 MixerBusPanner · output → Character |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №12 MultiSound · mixerGroup → №13 Footstep |
> | 8 | Timeline | — | modules → №12 MultiSound |
> | 9 | EventMixerMaster | — | effectChain → №14 MixerBusEffectChain · panner → №15 MixerBusPanner · mixer → №2 EventMixer |
> | 10 | MixerBusEffectChain | — | effects → №16 MixerBusFader |
> | 11 | MixerBusPanner | — | — |
> | 12 | MultiSound | isAsync = true · length = 0.14714583333333334 | modulators → №17 RandomizerModulator · sounds → №18 SingleSound, №19 SingleSound, №20 SingleSound |
> | 13 | EventMixerGroup | name = Footstep | effectChain → №21 MixerBusEffectChain · panner → №22 MixerBusPanner · output → №9 EventMixerMaster |
> | 14 | MixerBusEffectChain | — | effects → №23 MixerBusFader, №24 ProxyEffect, №25 ProxyEffect |
> | 15 | MixerBusPanner | — | — |
> | 16 | MixerBusFader | — | — |
> | 17 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 5 | — |
> | 18 | SingleSound | — | audioFile → Character/Footsteps/footsteps_enemy_01.ogg |
> | 19 | SingleSound | — | audioFile → Character/Footsteps/footsteps_enemy_02.ogg |
> | 20 | SingleSound | — | audioFile → Character/Footsteps/footsteps_enemy_03.ogg |
> | 21 | MixerBusEffectChain | — | effects → №26 MixerBusFader |
> | 22 | MixerBusPanner | — | — |
> | 23 | MixerBusFader | — | — |
> | 24 | ProxyEffect | inputFormat = 0 | preset → FMOD Spatializer |
> | 25 | ProxyEffect | inputFormat = 2 | preset → Reverb Send |
> | 26 | MixerBusFader | — | — |

## Health

Путь `event:/Character/Health` · GUID `{22f3fed6-2b45-4fff-aa85-5351bc5fe9cd}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Character → SFX → Master Bus |
| Дорожки | Heartbeat, Snapshot |
| Прямые ссылки на пресеты параметров | GameParameter |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Character/heartbeat.ogg`.

Состав документа по классам объектов: ADSRModulator × 1, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, GroupTrack × 2, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 4, MixerBusFader × 4, MixerBusPanner × 4, MixerInput × 1, ParameterProxy × 1, SingleSound × 1, SnapshotModule × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (28)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Health · outputFormat = 1 | folder → Character · tags → MasterTagFolder / ahdsr-modulator, MasterTagFolder / async, MasterTagFolder / initial-value, MasterTagFolder / loop-instrument, MasterTagFolder / parameter, MasterTagFolder / persistent, MasterTagFolder / single-instrument, MasterTagFolder / snapshot-instrument · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · timeline → №9 Timeline · parameters → №10 ParameterProxy · banks → SFX |
> | 2 | EventMixer | — | masterBus → №11 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №11 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №12 MixerBusEffectChain · panner → №13 MixerBusPanner · output → Character |
> | 5 | EventAutomatableProperties | isPersistent = true | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №14 SingleSound · mixerGroup → №15 Heartbeat |
> | 8 | GroupTrack | — | modules → №16 SnapshotModule · mixerGroup → №17 Snapshot |
> | 9 | Timeline | isProxyEnabled = false | — |
> | 10 | ParameterProxy | — | modules → №16 SnapshotModule, №14 SingleSound · preset → Health / GameParameter |
> | 11 | EventMixerMaster | — | effectChain → №18 MixerBusEffectChain · panner → №19 MixerBusPanner · mixer → №2 EventMixer |
> | 12 | MixerBusEffectChain | — | effects → №20 MixerBusFader |
> | 13 | MixerBusPanner | — | — |
> | 14 | SingleSound | length = 25.000001907348633 · looping = true | modulators → №21 ADSRModulator · audioFile → Character/heartbeat.ogg |
> | 15 | EventMixerGroup | name = Heartbeat | effectChain → №22 MixerBusEffectChain · panner → №23 MixerBusPanner · output → №11 EventMixerMaster |
> | 16 | SnapshotModule | length = 25.000001907348633 | event → Health Low |
> | 17 | EventMixerGroup | name = Snapshot | effectChain → №24 MixerBusEffectChain · panner → №25 MixerBusPanner · output → №11 EventMixerMaster |
> | 18 | MixerBusEffectChain | — | effects → №26 MixerBusFader |
> | 19 | MixerBusPanner | — | — |
> | 20 | MixerBusFader | — | — |
> | 21 | ADSRModulator | nameOfPropertyBeingModulated = volume · initialValue = -80 · attackTime = 0 · finalValue = -80 | — |
> | 22 | MixerBusEffectChain | — | effects → №27 MixerBusFader |
> | 23 | MixerBusPanner | — | — |
> | 24 | MixerBusEffectChain | — | effects → №28 MixerBusFader |
> | 25 | MixerBusPanner | — | — |
> | 26 | MixerBusFader | — | — |
> | 27 | MixerBusFader | — | — |
> | 28 | MixerBusFader | — | — |

## Player Footsteps

Путь `event:/Character/Player Footsteps` · GUID `{e905d401-76f5-4741-a885-f7844b244671}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Character → SFX → Master Bus |
| Дорожки | Footsteps |
| Прямые ссылки на пресеты параметров | GameParameter |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Character/Footsteps/footsteps_player_carpet_01.ogg`, `Character/Footsteps/footsteps_player_carpet_02.ogg`, `Character/Footsteps/footsteps_player_carpet_03.ogg`, `Character/Footsteps/footsteps_player_grass_01.ogg`, `Character/Footsteps/footsteps_player_grass_02.ogg`, `Character/Footsteps/footsteps_player_grass_03.ogg`, `Character/Footsteps/footsteps_player_wood_01.ogg`, `Character/Footsteps/footsteps_player_wood_02.ogg`, `Character/Footsteps/footsteps_player_wood_03.ogg`, `Character/Footsteps/footsteps_player_wood_04.ogg`.

Состав документа по классам объектов: Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 1, EventMixerMaster × 1, GroupTrack × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 3, MixerBusFader × 3, MixerBusPanner × 3, MixerInput × 1, MultiSound × 3, ParameterProxy × 1, ProxyEffect × 2, RandomizerModulator × 6, SingleSound × 10, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (41)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Player Footsteps · outputFormat = 2 | folder → Character · tags → MasterTagFolder / async, MasterTagFolder / hold-value, MasterTagFolder / labeled-parameter, MasterTagFolder / multi-instrument, MasterTagFolder / one-shot, MasterTagFolder / parameter, MasterTagFolder / random-modulator, MasterTagFolder / send, MasterTagFolder / spatializer · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack · timeline → №8 Timeline · parameters → №9 ParameterProxy · banks → SFX |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | masters → Player · effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Character |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 MultiSound, №14 MultiSound, №15 MultiSound · mixerGroup → №16 Footsteps |
> | 8 | Timeline | isProxyEnabled = false | — |
> | 9 | ParameterProxy | — | modules → №15 MultiSound, №14 MultiSound, №13 MultiSound · preset → Surface / GameParameter |
> | 10 | EventMixerMaster | — | effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №19 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | MultiSound | isAsync = true · start = 2 · voiceStealing = 3 | modulators → №20 RandomizerModulator, №21 RandomizerModulator · sounds → №22 SingleSound, №23 SingleSound, №24 SingleSound, №25 SingleSound |
> | 14 | MultiSound | isAsync = true · start = 1 · delayType = 0 · voiceStealing = 3 | modulators → №26 RandomizerModulator, №27 RandomizerModulator · sounds → №28 SingleSound, №29 SingleSound, №30 SingleSound |
> | 15 | MultiSound | isAsync = true · voiceStealing = 3 | modulators → №31 RandomizerModulator, №32 RandomizerModulator · sounds → №33 SingleSound, №34 SingleSound, №35 SingleSound |
> | 16 | EventMixerGroup | name = Footsteps | effectChain → №36 MixerBusEffectChain · panner → №37 MixerBusPanner · output → №10 EventMixerMaster |
> | 17 | MixerBusEffectChain | — | effects → №38 MixerBusFader, №39 ProxyEffect, №40 ProxyEffect |
> | 18 | MixerBusPanner | — | — |
> | 19 | MixerBusFader | — | — |
> | 20 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 3 | — |
> | 21 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 8.33333015 | — |
> | 22 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Footsteps/footsteps_player_wood_01.ogg |
> | 23 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Footsteps/footsteps_player_wood_02.ogg |
> | 24 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Footsteps/footsteps_player_wood_03.ogg |
> | 25 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Footsteps/footsteps_player_wood_04.ogg |
> | 26 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 3 | — |
> | 27 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 8.33333015 | — |
> | 28 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Footsteps/footsteps_player_grass_01.ogg |
> | 29 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Footsteps/footsteps_player_grass_02.ogg |
> | 30 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Footsteps/footsteps_player_grass_03.ogg |
> | 31 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 8.33333015 | — |
> | 32 | RandomizerModulator | nameOfPropertyBeingModulated = volume · amount = 3 | — |
> | 33 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Footsteps/footsteps_player_carpet_01.ogg |
> | 34 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Footsteps/footsteps_player_carpet_02.ogg |
> | 35 | SingleSound | length = 0 · voiceStealing = 3 | audioFile → Character/Footsteps/footsteps_player_carpet_03.ogg |
> | 36 | MixerBusEffectChain | — | effects → №41 MixerBusFader |
> | 37 | MixerBusPanner | — | — |
> | 38 | MixerBusFader | — | — |
> | 39 | ProxyEffect | inputFormat = 0 | preset → FMOD Spatializer |
> | 40 | ProxyEffect | inputFormat = 2 | preset → Reverb Send |
> | 41 | MixerBusFader | — | — |

## Radio Dialogue

Путь `event:/Character/Radio Dialogue` · GUID `{43c41f87-701f-4c25-a9a1-c619ca106412}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Character → SFX → Master Bus |
| Дорожки | VO, Static |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Character/Radio/placeholder_640166_main_meco.ogg`, `Character/noise_short.ogg`.

Состав документа по классам объектов: AutomationCurve × 1, AutomationPoint × 5, AutomationTrack × 1, Automator × 1, DistortionEffect × 1, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, GroupTrack × 2, LoopRegion × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 4, MixerBusFader × 4, MixerBusPanner × 4, MixerInput × 1, ParameterCondition × 1, ProgrammerSound × 1, Sidechain × 1, SingleSound × 1, ThreeEQEffect × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (39)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Radio Dialogue · outputFormat = 1 | folder → Character · tags → MasterTagFolder / async, MasterTagFolder / automation, MasterTagFolder / loop-instrument, MasterTagFolder / loop-region, MasterTagFolder / parameter, MasterTagFolder / programmer-instrument, MasterTagFolder / sidechain-effect, MasterTagFolder / sidechain-modulator, MasterTagFolder / single-instrument · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · timeline → №9 Timeline · banks → SFX |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Character |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 ProgrammerSound · mixerGroup → №14 VO |
> | 8 | GroupTrack | — | automationTracks → №15 AutomationTrack · modules → №16 SingleSound · mixerGroup → №17 Static |
> | 9 | Timeline | — | modules → №16 SingleSound, №13 ProgrammerSound · markers → №18 LoopRegion |
> | 10 | EventMixerMaster | — | effectChain → №19 MixerBusEffectChain · panner → №20 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №21 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | ProgrammerSound | isAsync = true · start = 0.28586400000000001 · length = 0.31775368245585678 · voiceStealing = 3 | placeholder → Character/Radio/placeholder_640166_main_meco.ogg |
> | 14 | EventMixerGroup | name = VO | effectChain → №22 MixerBusEffectChain · panner → №23 MixerBusPanner · output → №10 EventMixerMaster |
> | 15 | AutomationTrack | — | automator → №24 Automator |
> | 16 | SingleSound | isAsync = true · isCutoff = true · length = 0.99953297048732748 · voiceStealing = 3 · looping = true | audioFile → Character/noise_short.ogg |
> | 17 | EventMixerGroup | volume = -11 · name = Static | automators → №24 Automator · effectChain → №25 MixerBusEffectChain · panner → №26 MixerBusPanner · output → №10 EventMixerMaster |
> | 18 | LoopRegion | position = 0.46176644931831656 · length = 0.13916042463760309 | timeline → №9 Timeline · markerTrack → №6 MarkerTrack · triggerConditions → №27 ParameterCondition |
> | 19 | MixerBusEffectChain | — | effects → №28 DistortionEffect, №29 ThreeEQEffect, №30 MixerBusFader |
> | 20 | MixerBusPanner | — | — |
> | 21 | MixerBusFader | — | — |
> | 22 | MixerBusEffectChain | — | effects → №31 MixerBusFader, №32 Sidechain |
> | 23 | MixerBusPanner | — | — |
> | 24 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №33 AutomationCurve |
> | 25 | MixerBusEffectChain | — | effects → №34 MixerBusFader |
> | 26 | MixerBusPanner | — | — |
> | 27 | ParameterCondition | minimum = 0.10000000149011612 · maximum = 1 | parameter → VO Sidechain / GameParameter |
> | 28 | DistortionEffect | level = 0.800000012 | — |
> | 29 | ThreeEQEffect | lowGain = -18.5 · highGain = -74 | — |
> | 30 | MixerBusFader | — | — |
> | 31 | MixerBusFader | — | — |
> | 32 | Sidechain | — | — |
> | 33 | AutomationCurve | — | parameter → №9 Timeline · automationPoints → №35 AutomationPoint, №36 AutomationPoint, №37 AutomationPoint, №38 AutomationPoint, №39 AutomationPoint |
> | 34 | MixerBusFader | — | — |
> | 35 | AutomationPoint | position = 0.14117499999999999 · value = -20 | — |
> | 36 | AutomationPoint | position = 0.114893 · value = 0 | — |
> | 37 | AutomationPoint | position = 0 · value = 0 | — |
> | 38 | AutomationPoint | position = 0.61576500000000001 · value = -20 | — |
> | 39 | AutomationPoint | position = 0.61876900000000001 · value = 0 | — |
