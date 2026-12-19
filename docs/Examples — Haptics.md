# Examples — Haptics

[[08 Анатомия Examples]] · [[02 События и инструменты]]

## box_open

Путь `event:/Haptics/box_open` · GUID `{507e4409-9c79-44a7-8941-9266490c683b}`

| Связь | Значение |
|---|---|
| Банк | Haptics |
| Основной выход | Master Bus |
| Дорожки | Audio, Haptic |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Haptics/box_open.ogg`.

Состав документа по классам объектов: DataPluginParameter × 2, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, FloatPluginParameter × 2, GroupTrack × 2, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 4, MixerBusFader × 4, MixerBusPanner × 4, MixerInput × 1, Plugin × 1, PluginSound × 1, SingleSound × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (31)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = box_open · outputFormat = 2 | folder → Haptics · tags → MasterTagFolder / haptic · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · timeline → №9 Timeline · banks → Haptics |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Master Bus |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 SingleSound · mixerGroup → №14 Audio |
> | 8 | GroupTrack | — | modules → №15 PluginSound · mixerGroup → №16 Haptic |
> | 9 | Timeline | — | modules → №13 SingleSound, №15 PluginSound |
> | 10 | EventMixerMaster | — | effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №19 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | SingleSound | length = 1.1626666666666667 | audioFile → Haptics/box_open.ogg |
> | 14 | EventMixerGroup | name = Audio | effectChain → №20 MixerBusEffectChain · panner → №21 MixerBusPanner · output → №10 EventMixerMaster |
> | 15 | PluginSound | length = 1.1626666666666667 | plugin → №22 Plugin |
> | 16 | EventMixerGroup | name = Haptic | effectChain → №23 MixerBusEffectChain · panner → №24 MixerBusPanner · output → №10 EventMixerMaster |
> | 17 | MixerBusEffectChain | — | effects → №25 MixerBusFader |
> | 18 | MixerBusPanner | — | — |
> | 19 | MixerBusFader | — | — |
> | 20 | MixerBusEffectChain | — | effects → №26 MixerBusFader |
> | 21 | MixerBusPanner | — | — |
> | 22 | Plugin | identifier = FMOD Haptics | pluginParameters → №27 Clip, №28 Finite Length, №29 Intensity Left, №30 Intensity Right |
> | 23 | MixerBusEffectChain | — | effects → №31 MixerBusFader |
> | 24 | MixerBusPanner | — | — |
> | 25 | MixerBusFader | — | — |
> | 26 | MixerBusFader | — | — |
> | 27 | DataPluginParameter | name = Clip · dataType = 0 | referenceableData → Haptics/box_open.haptic |
> | 28 | DataPluginParameter | name = Finite Length · dataType = -8 | — |
> | 29 | FloatPluginParameter | name = Intensity Left · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 30 | FloatPluginParameter | name = Intensity Right · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 31 | MixerBusFader | — | — |

## car_engine

Путь `event:/Haptics/car_engine` · GUID `{94d9826b-16c1-445a-a863-81ca6f6bf999}`

| Связь | Значение |
|---|---|
| Банк | Haptics |
| Основной выход | Master Bus |
| Дорожки | Audio, Haptic |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Haptics/car_engine.ogg`.

Состав документа по классам объектов: DataPluginParameter × 2, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, FloatPluginParameter × 2, GroupTrack × 2, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 4, MixerBusFader × 4, MixerBusPanner × 4, MixerInput × 1, Plugin × 1, PluginSound × 1, SingleSound × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (31)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = car_engine · outputFormat = 2 | folder → Haptics · tags → MasterTagFolder / haptic · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · timeline → №9 Timeline · banks → Haptics |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Master Bus |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 SingleSound · mixerGroup → №14 Audio |
> | 8 | GroupTrack | — | modules → №15 PluginSound · mixerGroup → №16 Haptic |
> | 9 | Timeline | — | modules → №13 SingleSound, №15 PluginSound |
> | 10 | EventMixerMaster | — | effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №19 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | SingleSound | length = 10.5985625 | audioFile → Haptics/car_engine.ogg |
> | 14 | EventMixerGroup | name = Audio | effectChain → №20 MixerBusEffectChain · panner → №21 MixerBusPanner · output → №10 EventMixerMaster |
> | 15 | PluginSound | length = 10.5985625 | plugin → №22 Plugin |
> | 16 | EventMixerGroup | name = Haptic | effectChain → №23 MixerBusEffectChain · panner → №24 MixerBusPanner · output → №10 EventMixerMaster |
> | 17 | MixerBusEffectChain | — | effects → №25 MixerBusFader |
> | 18 | MixerBusPanner | — | — |
> | 19 | MixerBusFader | — | — |
> | 20 | MixerBusEffectChain | — | effects → №26 MixerBusFader |
> | 21 | MixerBusPanner | — | — |
> | 22 | Plugin | identifier = FMOD Haptics | pluginParameters → №27 Clip, №28 Finite Length, №29 Intensity Left, №30 Intensity Right |
> | 23 | MixerBusEffectChain | — | effects → №31 MixerBusFader |
> | 24 | MixerBusPanner | — | — |
> | 25 | MixerBusFader | — | — |
> | 26 | MixerBusFader | — | — |
> | 27 | DataPluginParameter | name = Clip · dataType = 0 | referenceableData → Haptics/car_engine.haptic |
> | 28 | DataPluginParameter | name = Finite Length · dataType = -8 | — |
> | 29 | FloatPluginParameter | name = Intensity Left · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 30 | FloatPluginParameter | name = Intensity Right · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 31 | MixerBusFader | — | — |

## knapsack_open

Путь `event:/Haptics/knapsack_open` · GUID `{903988af-df31-4d76-81d6-cbf5de60c09c}`

| Связь | Значение |
|---|---|
| Банк | Haptics |
| Основной выход | Master Bus |
| Дорожки | Audio, Haptic |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Haptics/knapsack_open.ogg`.

Состав документа по классам объектов: DataPluginParameter × 2, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, FloatPluginParameter × 2, GroupTrack × 2, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 4, MixerBusFader × 4, MixerBusPanner × 4, MixerInput × 1, Plugin × 1, PluginSound × 1, SingleSound × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (31)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = knapsack_open · outputFormat = 2 | folder → Haptics · tags → MasterTagFolder / haptic · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · timeline → №9 Timeline · banks → Haptics |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Master Bus |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 SingleSound · mixerGroup → №14 Audio |
> | 8 | GroupTrack | — | modules → №15 PluginSound · mixerGroup → №16 Haptic |
> | 9 | Timeline | — | modules → №13 SingleSound, №15 PluginSound |
> | 10 | EventMixerMaster | — | effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №19 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | SingleSound | length = 1.4889375 | audioFile → Haptics/knapsack_open.ogg |
> | 14 | EventMixerGroup | name = Audio | effectChain → №20 MixerBusEffectChain · panner → №21 MixerBusPanner · output → №10 EventMixerMaster |
> | 15 | PluginSound | length = 1.4889375 | plugin → №22 Plugin |
> | 16 | EventMixerGroup | name = Haptic | effectChain → №23 MixerBusEffectChain · panner → №24 MixerBusPanner · output → №10 EventMixerMaster |
> | 17 | MixerBusEffectChain | — | effects → №25 MixerBusFader |
> | 18 | MixerBusPanner | — | — |
> | 19 | MixerBusFader | — | — |
> | 20 | MixerBusEffectChain | — | effects → №26 MixerBusFader |
> | 21 | MixerBusPanner | — | — |
> | 22 | Plugin | identifier = FMOD Haptics | pluginParameters → №27 Clip, №28 Finite Length, №29 Intensity Left, №30 Intensity Right |
> | 23 | MixerBusEffectChain | — | effects → №31 MixerBusFader |
> | 24 | MixerBusPanner | — | — |
> | 25 | MixerBusFader | — | — |
> | 26 | MixerBusFader | — | — |
> | 27 | DataPluginParameter | name = Clip · dataType = 0 | referenceableData → Haptics/knapsack_open.haptic |
> | 28 | DataPluginParameter | name = Finite Length · dataType = -8 | — |
> | 29 | FloatPluginParameter | name = Intensity Left · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 30 | FloatPluginParameter | name = Intensity Right · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 31 | MixerBusFader | — | — |

## pool_ball

Путь `event:/Haptics/pool_ball` · GUID `{6c3e9673-3a33-4b37-8c55-515ed86fb927}`

| Связь | Значение |
|---|---|
| Банк | Haptics |
| Основной выход | Master Bus |
| Дорожки | Audio, Haptic |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Haptics/pool_ball.ogg`.

Состав документа по классам объектов: DataPluginParameter × 2, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, FloatPluginParameter × 2, GroupTrack × 2, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 4, MixerBusFader × 4, MixerBusPanner × 4, MixerInput × 1, Plugin × 1, PluginSound × 1, SingleSound × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (31)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = pool_ball · outputFormat = 2 | folder → Haptics · tags → MasterTagFolder / haptic · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · timeline → №9 Timeline · banks → Haptics |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Master Bus |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 SingleSound · mixerGroup → №14 Audio |
> | 8 | GroupTrack | — | modules → №15 PluginSound · mixerGroup → №16 Haptic |
> | 9 | Timeline | — | modules → №13 SingleSound, №15 PluginSound |
> | 10 | EventMixerMaster | — | effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №19 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | SingleSound | length = 1.0475000000000001 | audioFile → Haptics/pool_ball.ogg |
> | 14 | EventMixerGroup | name = Audio | effectChain → №20 MixerBusEffectChain · panner → №21 MixerBusPanner · output → №10 EventMixerMaster |
> | 15 | PluginSound | length = 1.0475000000000001 | plugin → №22 Plugin |
> | 16 | EventMixerGroup | name = Haptic | effectChain → №23 MixerBusEffectChain · panner → №24 MixerBusPanner · output → №10 EventMixerMaster |
> | 17 | MixerBusEffectChain | — | effects → №25 MixerBusFader |
> | 18 | MixerBusPanner | — | — |
> | 19 | MixerBusFader | — | — |
> | 20 | MixerBusEffectChain | — | effects → №26 MixerBusFader |
> | 21 | MixerBusPanner | — | — |
> | 22 | Plugin | identifier = FMOD Haptics | pluginParameters → №27 Clip, №28 Finite Length, №29 Intensity Left, №30 Intensity Right |
> | 23 | MixerBusEffectChain | — | effects → №31 MixerBusFader |
> | 24 | MixerBusPanner | — | — |
> | 25 | MixerBusFader | — | — |
> | 26 | MixerBusFader | — | — |
> | 27 | DataPluginParameter | name = Clip · dataType = 0 | referenceableData → Haptics/pool_ball.haptic |
> | 28 | DataPluginParameter | name = Finite Length · dataType = -8 | — |
> | 29 | FloatPluginParameter | name = Intensity Left · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 30 | FloatPluginParameter | name = Intensity Right · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 31 | MixerBusFader | — | — |

## rain_under_umbrella

Путь `event:/Haptics/rain_under_umbrella` · GUID `{57735fe8-15a7-4bff-8e77-1386f8bd7e11}`

| Связь | Значение |
|---|---|
| Банк | Haptics |
| Основной выход | Master Bus |
| Дорожки | Audio, Haptic |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Haptics/rain_under_umbrella.ogg`.

Состав документа по классам объектов: DataPluginParameter × 2, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, FloatPluginParameter × 2, GroupTrack × 2, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 4, MixerBusFader × 4, MixerBusPanner × 4, MixerInput × 1, Plugin × 1, PluginSound × 1, SingleSound × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (31)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = rain_under_umbrella · outputFormat = 2 | folder → Haptics · tags → MasterTagFolder / haptic · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · timeline → №9 Timeline · banks → Haptics |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Master Bus |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 SingleSound · mixerGroup → №14 Audio |
> | 8 | GroupTrack | — | modules → №15 PluginSound · mixerGroup → №16 Haptic |
> | 9 | Timeline | — | modules → №13 SingleSound, №15 PluginSound |
> | 10 | EventMixerMaster | — | effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №19 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | SingleSound | length = 8 | audioFile → Haptics/rain_under_umbrella.ogg |
> | 14 | EventMixerGroup | name = Audio | effectChain → №20 MixerBusEffectChain · panner → №21 MixerBusPanner · output → №10 EventMixerMaster |
> | 15 | PluginSound | length = 8 | plugin → №22 Plugin |
> | 16 | EventMixerGroup | name = Haptic | effectChain → №23 MixerBusEffectChain · panner → №24 MixerBusPanner · output → №10 EventMixerMaster |
> | 17 | MixerBusEffectChain | — | effects → №25 MixerBusFader |
> | 18 | MixerBusPanner | — | — |
> | 19 | MixerBusFader | — | — |
> | 20 | MixerBusEffectChain | — | effects → №26 MixerBusFader |
> | 21 | MixerBusPanner | — | — |
> | 22 | Plugin | identifier = FMOD Haptics | pluginParameters → №27 Clip, №28 Finite Length, №29 Intensity Left, №30 Intensity Right |
> | 23 | MixerBusEffectChain | — | effects → №31 MixerBusFader |
> | 24 | MixerBusPanner | — | — |
> | 25 | MixerBusFader | — | — |
> | 26 | MixerBusFader | — | — |
> | 27 | DataPluginParameter | name = Clip · dataType = 0 | referenceableData → Haptics/rain_under_umbrella.haptic |
> | 28 | DataPluginParameter | name = Finite Length · dataType = -8 | — |
> | 29 | FloatPluginParameter | name = Intensity Left · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 30 | FloatPluginParameter | name = Intensity Right · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 31 | MixerBusFader | — | — |

## servo

Путь `event:/Haptics/servo` · GUID `{a6c468cd-f16a-45c9-b0cb-7dab04d03f7b}`

| Связь | Значение |
|---|---|
| Банк | Haptics |
| Основной выход | Master Bus |
| Дорожки | Audio, Haptic |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Haptics/servo.ogg`.

Состав документа по классам объектов: DataPluginParameter × 2, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, FloatPluginParameter × 2, GroupTrack × 2, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 4, MixerBusFader × 4, MixerBusPanner × 4, MixerInput × 1, Plugin × 1, PluginSound × 1, SingleSound × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (31)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = servo · outputFormat = 2 | folder → Haptics · tags → MasterTagFolder / haptic · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · timeline → №9 Timeline · banks → Haptics |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Master Bus |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 SingleSound · mixerGroup → №14 Audio |
> | 8 | GroupTrack | — | modules → №15 PluginSound · mixerGroup → №16 Haptic |
> | 9 | Timeline | — | modules → №13 SingleSound, №15 PluginSound |
> | 10 | EventMixerMaster | — | effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №19 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | SingleSound | length = 4.0746666666666664 | audioFile → Haptics/servo.ogg |
> | 14 | EventMixerGroup | name = Audio | effectChain → №20 MixerBusEffectChain · panner → №21 MixerBusPanner · output → №10 EventMixerMaster |
> | 15 | PluginSound | length = 4.0746666666666664 | plugin → №22 Plugin |
> | 16 | EventMixerGroup | name = Haptic | effectChain → №23 MixerBusEffectChain · panner → №24 MixerBusPanner · output → №10 EventMixerMaster |
> | 17 | MixerBusEffectChain | — | effects → №25 MixerBusFader |
> | 18 | MixerBusPanner | — | — |
> | 19 | MixerBusFader | — | — |
> | 20 | MixerBusEffectChain | — | effects → №26 MixerBusFader |
> | 21 | MixerBusPanner | — | — |
> | 22 | Plugin | identifier = FMOD Haptics | pluginParameters → №27 Clip, №28 Finite Length, №29 Intensity Left, №30 Intensity Right |
> | 23 | MixerBusEffectChain | — | effects → №31 MixerBusFader |
> | 24 | MixerBusPanner | — | — |
> | 25 | MixerBusFader | — | — |
> | 26 | MixerBusFader | — | — |
> | 27 | DataPluginParameter | name = Clip · dataType = 0 | referenceableData → Haptics/servo.haptic |
> | 28 | DataPluginParameter | name = Finite Length · dataType = -8 | — |
> | 29 | FloatPluginParameter | name = Intensity Left · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 30 | FloatPluginParameter | name = Intensity Right · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 31 | MixerBusFader | — | — |

## shotgun_m1014_fire

Путь `event:/Haptics/shotgun_m1014_fire` · GUID `{e8f7e472-e619-444c-85df-2b1333e917f9}`

| Связь | Значение |
|---|---|
| Банк | Haptics |
| Основной выход | Master Bus |
| Дорожки | Audio, Haptic |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Haptics/shotgun_m1014_fire.ogg`.

Состав документа по классам объектов: AutomationPoint × 2, DataPluginParameter × 2, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, FadeCurve × 1, FloatPluginParameter × 2, GroupTrack × 2, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 4, MixerBusFader × 4, MixerBusPanner × 4, MixerInput × 1, Plugin × 1, PluginSound × 1, SingleSound × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (34)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = shotgun_m1014_fire · outputFormat = 2 | folder → Haptics · tags → MasterTagFolder / haptic · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · timeline → №9 Timeline · banks → Haptics |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Master Bus |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 SingleSound · mixerGroup → №14 Audio |
> | 8 | GroupTrack | — | modules → №15 PluginSound · mixerGroup → №16 Haptic |
> | 9 | Timeline | — | modules → №13 SingleSound, №15 PluginSound |
> | 10 | EventMixerMaster | — | effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №19 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | SingleSound | length = 3.1678911564625851 | audioFile → Haptics/shotgun_m1014_fire.ogg |
> | 14 | EventMixerGroup | name = Audio | effectChain → №20 MixerBusEffectChain · panner → №21 MixerBusPanner · output → №10 EventMixerMaster |
> | 15 | PluginSound | length = 3.1678911564625851 | fadeOutCurve → №22 FadeCurve · plugin → №23 Plugin |
> | 16 | EventMixerGroup | name = Haptic | effectChain → №24 MixerBusEffectChain · panner → №25 MixerBusPanner · output → №10 EventMixerMaster |
> | 17 | MixerBusEffectChain | — | effects → №26 MixerBusFader |
> | 18 | MixerBusPanner | — | — |
> | 19 | MixerBusFader | — | — |
> | 20 | MixerBusEffectChain | — | effects → №27 MixerBusFader |
> | 21 | MixerBusPanner | — | — |
> | 22 | FadeCurve | — | startPoint → №28 AutomationPoint · endPoint → №29 AutomationPoint |
> | 23 | Plugin | identifier = FMOD Haptics | pluginParameters → №30 Clip, №31 Finite Length, №32 Intensity Left, №33 Intensity Right |
> | 24 | MixerBusEffectChain | — | effects → №34 MixerBusFader |
> | 25 | MixerBusPanner | — | — |
> | 26 | MixerBusFader | — | — |
> | 27 | MixerBusFader | — | — |
> | 28 | AutomationPoint | position = 3.1678911564625851 · value = 1 · curveShape = 0.25471893 | — |
> | 29 | AutomationPoint | position = 3.1678911564625851 · value = 0 | — |
> | 30 | DataPluginParameter | name = Clip · dataType = 0 | referenceableData → Haptics/shotgun_m1014_fire.haptic |
> | 31 | DataPluginParameter | name = Finite Length · dataType = -8 | — |
> | 32 | FloatPluginParameter | name = Intensity Left · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 33 | FloatPluginParameter | name = Intensity Right · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 34 | MixerBusFader | — | — |

## shotgun_m1014_prime_in

Путь `event:/Haptics/shotgun_m1014_prime_in` · GUID `{216f6a4c-6511-45a0-a7f8-d781d9ed274f}`

| Связь | Значение |
|---|---|
| Банк | Haptics |
| Основной выход | Master Bus |
| Дорожки | Audio, Haptic |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Haptics/shotgun_m1014_prime_in.ogg`.

Состав документа по классам объектов: DataPluginParameter × 2, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, FloatPluginParameter × 2, GroupTrack × 2, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 4, MixerBusFader × 4, MixerBusPanner × 4, MixerInput × 1, Plugin × 1, PluginSound × 1, SingleSound × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (31)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = shotgun_m1014_prime_in · outputFormat = 2 | folder → Haptics · tags → MasterTagFolder / haptic · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · timeline → №9 Timeline · banks → Haptics |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Master Bus |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 SingleSound · mixerGroup → №14 Audio |
> | 8 | GroupTrack | — | modules → №15 PluginSound · mixerGroup → №16 Haptic |
> | 9 | Timeline | — | modules → №13 SingleSound, №15 PluginSound |
> | 10 | EventMixerMaster | — | effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №19 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | SingleSound | length = 0.2795011337868481 | audioFile → Haptics/shotgun_m1014_prime_in.ogg |
> | 14 | EventMixerGroup | name = Audio | effectChain → №20 MixerBusEffectChain · panner → №21 MixerBusPanner · output → №10 EventMixerMaster |
> | 15 | PluginSound | length = 0.2795011337868481 | plugin → №22 Plugin |
> | 16 | EventMixerGroup | name = Haptic | effectChain → №23 MixerBusEffectChain · panner → №24 MixerBusPanner · output → №10 EventMixerMaster |
> | 17 | MixerBusEffectChain | — | effects → №25 MixerBusFader |
> | 18 | MixerBusPanner | — | — |
> | 19 | MixerBusFader | — | — |
> | 20 | MixerBusEffectChain | — | effects → №26 MixerBusFader |
> | 21 | MixerBusPanner | — | — |
> | 22 | Plugin | identifier = FMOD Haptics | pluginParameters → №27 Clip, №28 Finite Length, №29 Intensity Left, №30 Intensity Right |
> | 23 | MixerBusEffectChain | — | effects → №31 MixerBusFader |
> | 24 | MixerBusPanner | — | — |
> | 25 | MixerBusFader | — | — |
> | 26 | MixerBusFader | — | — |
> | 27 | DataPluginParameter | name = Clip · dataType = 0 | referenceableData → Haptics/shotgun_m1014_prime_in.haptic |
> | 28 | DataPluginParameter | name = Finite Length · dataType = -8 | — |
> | 29 | FloatPluginParameter | name = Intensity Left · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 30 | FloatPluginParameter | name = Intensity Right · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 31 | MixerBusFader | — | — |

## shotgun_m1014_prime_out

Путь `event:/Haptics/shotgun_m1014_prime_out` · GUID `{9f7680dc-b4e5-416c-acff-ca5fc3462474}`

| Связь | Значение |
|---|---|
| Банк | Haptics |
| Основной выход | Master Bus |
| Дорожки | Audio, Haptic |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Haptics/shotgun_m1014_prime_out.ogg`.

Состав документа по классам объектов: DataPluginParameter × 2, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, FloatPluginParameter × 2, GroupTrack × 2, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 4, MixerBusFader × 4, MixerBusPanner × 4, MixerInput × 1, Plugin × 1, PluginSound × 1, SingleSound × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (31)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = shotgun_m1014_prime_out · outputFormat = 2 | folder → Haptics · tags → MasterTagFolder / haptic · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · timeline → №9 Timeline · banks → Haptics |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Master Bus |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 SingleSound · mixerGroup → №14 Audio |
> | 8 | GroupTrack | — | modules → №15 PluginSound · mixerGroup → №16 Haptic |
> | 9 | Timeline | — | modules → №13 SingleSound, №15 PluginSound |
> | 10 | EventMixerMaster | — | effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №19 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | SingleSound | length = 0.36331065759637188 | audioFile → Haptics/shotgun_m1014_prime_out.ogg |
> | 14 | EventMixerGroup | name = Audio | effectChain → №20 MixerBusEffectChain · panner → №21 MixerBusPanner · output → №10 EventMixerMaster |
> | 15 | PluginSound | length = 0.36331065759637188 | plugin → №22 Plugin |
> | 16 | EventMixerGroup | name = Haptic | effectChain → №23 MixerBusEffectChain · panner → №24 MixerBusPanner · output → №10 EventMixerMaster |
> | 17 | MixerBusEffectChain | — | effects → №25 MixerBusFader |
> | 18 | MixerBusPanner | — | — |
> | 19 | MixerBusFader | — | — |
> | 20 | MixerBusEffectChain | — | effects → №26 MixerBusFader |
> | 21 | MixerBusPanner | — | — |
> | 22 | Plugin | identifier = FMOD Haptics | pluginParameters → №27 Clip, №28 Finite Length, №29 Intensity Left, №30 Intensity Right |
> | 23 | MixerBusEffectChain | — | effects → №31 MixerBusFader |
> | 24 | MixerBusPanner | — | — |
> | 25 | MixerBusFader | — | — |
> | 26 | MixerBusFader | — | — |
> | 27 | DataPluginParameter | name = Clip · dataType = 0 | referenceableData → Haptics/shotgun_m1014_prime_out.haptic |
> | 28 | DataPluginParameter | name = Finite Length · dataType = -8 | — |
> | 29 | FloatPluginParameter | name = Intensity Left · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 30 | FloatPluginParameter | name = Intensity Right · value = 100 · curve = {(0.000000,0.000000)(1.000000,100.000000)} | — |
> | 31 | MixerBusFader | — | — |
