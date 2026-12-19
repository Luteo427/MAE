# Examples — UI

[[08 Анатомия Examples]] · [[02 События и инструменты]]

## Cancel

Путь `event:/UI/Cancel` · GUID `{2a3e48e6-94fc-4363-9468-33d2dd4d7b00}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | UI → Master Bus |
| Дорожки | Cancel |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `UI/ui_cancel.ogg`.

Состав документа по классам объектов: Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 1, EventMixerMaster × 1, GroupTrack × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 3, MixerBusFader × 3, MixerBusPanner × 3, MixerInput × 1, SingleSound × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (20)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Cancel · outputFormat = 1 | folder → UI · tags → MasterTagFolder / one-shot, MasterTagFolder / single-instrument · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack · timeline → №8 Timeline · banks → SFX |
> | 2 | EventMixer | — | masterBus → №9 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №9 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №10 MixerBusEffectChain · panner → №11 MixerBusPanner · output → UI |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №12 SingleSound · mixerGroup → №13 Cancel |
> | 8 | Timeline | — | modules → №12 SingleSound |
> | 9 | EventMixerMaster | — | effectChain → №14 MixerBusEffectChain · panner → №15 MixerBusPanner · mixer → №2 EventMixer |
> | 10 | MixerBusEffectChain | — | effects → №16 MixerBusFader |
> | 11 | MixerBusPanner | — | — |
> | 12 | SingleSound | length = 1.0262291666666667 · voiceStealing = 3 | audioFile → UI/ui_cancel.ogg |
> | 13 | EventMixerGroup | name = Cancel | effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · output → №9 EventMixerMaster |
> | 14 | MixerBusEffectChain | — | effects → №19 MixerBusFader |
> | 15 | MixerBusPanner | — | — |
> | 16 | MixerBusFader | — | — |
> | 17 | MixerBusEffectChain | — | effects → №20 MixerBusFader |
> | 18 | MixerBusPanner | — | — |
> | 19 | MixerBusFader | — | — |
> | 20 | MixerBusFader | — | — |

## Okay

Путь `event:/UI/Okay` · GUID `{92479e97-94c6-4564-9e33-efbeec59b34a}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | UI → Master Bus |
| Дорожки | Okay |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `UI/ui_okay.ogg`.

Состав документа по классам объектов: Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 1, EventMixerMaster × 1, GroupTrack × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 3, MixerBusFader × 3, MixerBusPanner × 3, MixerInput × 1, SingleSound × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (20)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Okay · outputFormat = 1 | folder → UI · tags → MasterTagFolder / one-shot, MasterTagFolder / single-instrument · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack · timeline → №8 Timeline · banks → SFX |
> | 2 | EventMixer | — | masterBus → №9 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №9 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №10 MixerBusEffectChain · panner → №11 MixerBusPanner · output → UI |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №12 SingleSound · mixerGroup → №13 Okay |
> | 8 | Timeline | — | modules → №12 SingleSound |
> | 9 | EventMixerMaster | — | effectChain → №14 MixerBusEffectChain · panner → №15 MixerBusPanner · mixer → №2 EventMixer |
> | 10 | MixerBusEffectChain | — | effects → №16 MixerBusFader |
> | 11 | MixerBusPanner | — | — |
> | 12 | SingleSound | length = 0.9175416666666667 · voiceStealing = 3 | audioFile → UI/ui_okay.ogg |
> | 13 | EventMixerGroup | name = Okay | effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · output → №9 EventMixerMaster |
> | 14 | MixerBusEffectChain | — | effects → №19 MixerBusFader |
> | 15 | MixerBusPanner | — | — |
> | 16 | MixerBusFader | — | — |
> | 17 | MixerBusEffectChain | — | effects → №20 MixerBusFader |
> | 18 | MixerBusPanner | — | — |
> | 19 | MixerBusFader | — | — |
> | 20 | MixerBusFader | — | — |
