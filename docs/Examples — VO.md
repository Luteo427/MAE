# Examples — VO

[[08 Анатомия Examples]] · [[02 События и инструменты]]

## Main Menu

Путь `event:/VO/Main Menu` · GUID `{a7b81216-fb0b-4b9c-9e7d-b897825d9821}`

| Связь | Значение |
|---|---|
| Банк | VO |
| Основной выход | VO → Master Bus |
| Дорожки | Main Menu |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `VO/English/vo_en_main_menu.ogg`.

Состав документа по классам объектов: Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 1, EventMixerMaster × 1, GroupTrack × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 3, MixerBusFader × 3, MixerBusPanner × 3, MixerInput × 1, SingleSound × 1, Timeline × 1, UserProperty × 1.

> [!info]- Объекты, свойства и связи в XML (21)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Main Menu · outputFormat = 0 | folder → VO · tags → MasterTagFolder / one-shot, MasterTagFolder / single-instrument · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack · timeline → №8 Timeline · userProperties → №9 UserProperty · banks → VO |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → VO |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 SingleSound · mixerGroup → №14 Main Menu |
> | 8 | Timeline | — | modules → №13 SingleSound |
> | 9 | UserProperty | key = subtitle · value = This is the main menu. | — |
> | 10 | EventMixerMaster | — | effectChain → №15 MixerBusEffectChain · panner → №16 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №17 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | SingleSound | length = 1.8591666666666666 · voiceStealing = 3 · volume = 6 | audioFile → VO/English/vo_en_main_menu.ogg |
> | 14 | EventMixerGroup | name = Main Menu | effectChain → №18 MixerBusEffectChain · panner → №19 MixerBusPanner · output → №10 EventMixerMaster |
> | 15 | MixerBusEffectChain | — | effects → №20 MixerBusFader |
> | 16 | MixerBusPanner | — | — |
> | 17 | MixerBusFader | — | — |
> | 18 | MixerBusEffectChain | — | effects → №21 MixerBusFader |
> | 19 | MixerBusPanner | — | — |
> | 20 | MixerBusFader | — | — |
> | 21 | MixerBusFader | — | — |

## Welcome

Путь `event:/VO/Welcome` · GUID `{d7eabb29-abd9-4057-b408-eef937d66f2a}`

| Связь | Значение |
|---|---|
| Банк | VO |
| Основной выход | VO → Master Bus |
| Дорожки | Welcome |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `VO/English/vo_en_welcome.ogg`.

Состав документа по классам объектов: Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 1, EventMixerMaster × 1, GroupTrack × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 3, MixerBusFader × 3, MixerBusPanner × 3, MixerInput × 1, SingleSound × 1, Timeline × 1, UserProperty × 1.

> [!info]- Объекты, свойства и связи в XML (21)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Welcome · outputFormat = 0 | folder → VO · tags → MasterTagFolder / one-shot, MasterTagFolder / single-instrument · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack · timeline → №8 Timeline · userProperties → №9 UserProperty · banks → VO |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → VO |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №13 SingleSound · mixerGroup → №14 Welcome |
> | 8 | Timeline | — | modules → №13 SingleSound |
> | 9 | UserProperty | key = subtitle · value = Welcome to the FMOD tutorial. | — |
> | 10 | EventMixerMaster | — | effectChain → №15 MixerBusEffectChain · panner → №16 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №17 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | SingleSound | length = 2.1829166666666668 · voiceStealing = 3 | audioFile → VO/English/vo_en_welcome.ogg |
> | 14 | EventMixerGroup | name = Welcome | effectChain → №18 MixerBusEffectChain · panner → №19 MixerBusPanner · output → №10 EventMixerMaster |
> | 15 | MixerBusEffectChain | — | effects → №20 MixerBusFader |
> | 16 | MixerBusPanner | — | — |
> | 17 | MixerBusFader | — | — |
> | 18 | MixerBusEffectChain | — | effects → №21 MixerBusFader |
> | 19 | MixerBusPanner | — | — |
> | 20 | MixerBusFader | — | — |
> | 21 | MixerBusFader | — | — |
