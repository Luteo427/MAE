# Examples — Interactables

[[08 Анатомия Examples]] · [[02 События и инструменты]]

## Barrel Roll

Путь `event:/Interactables/Barrel Roll` · GUID `{c42c2240-c4b6-42ed-a473-1a47f19945ea}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Objects → SFX → Master Bus |
| Дорожки | Rolling |
| Прямые ссылки на пресеты параметров | GameParameter |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Interactables/barrel_rolling_loop.ogg`.

Состав документа по классам объектов: AutomationCurve × 1, AutomationPoint × 4, AutomationTrack × 1, Automator × 1, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 1, EventMixerMaster × 1, FadeCurve × 1, GroupTrack × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 3, MixerBusFader × 3, MixerBusPanner × 3, MixerInput × 1, ParameterProxy × 1, ProxyEffect × 2, RandomizerModulator × 1, SingleSound × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (32)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Barrel Roll · outputFormat = 2 | folder → Interactables · tags → MasterTagFolder / async, MasterTagFolder / automation, MasterTagFolder / fade, MasterTagFolder / loop-instrument, MasterTagFolder / parameter, MasterTagFolder / persistent, MasterTagFolder / send, MasterTagFolder / single-instrument, MasterTagFolder / start-offset · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack · timeline → №8 Timeline · parameters → №9 ParameterProxy · banks → SFX |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Objects |
> | 5 | EventAutomatableProperties | isPersistent = true · dopplerEnabled = true | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | automationTracks → №13 AutomationTrack · modules → №14 SingleSound · mixerGroup → №15 Rolling |
> | 8 | Timeline | isProxyEnabled = false | — |
> | 9 | ParameterProxy | — | modules → №14 SingleSound · preset → Speed / GameParameter |
> | 10 | EventMixerMaster | — | effectChain → №16 MixerBusEffectChain · panner → №17 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №18 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | AutomationTrack | — | automator → №19 Automator |
> | 14 | SingleSound | isCutoff = true · length = 8 · startOffset = 50.5 · looping = true | automators → №19 Automator · modulators → №20 RandomizerModulator · fadeInCurve → №21 FadeCurve · audioFile → Interactables/barrel_rolling_loop.ogg |
> | 15 | EventMixerGroup | name = Rolling | effectChain → №22 MixerBusEffectChain · panner → №23 MixerBusPanner · output → №10 EventMixerMaster |
> | 16 | MixerBusEffectChain | — | effects → №24 MixerBusFader, №25 ProxyEffect, №26 ProxyEffect |
> | 17 | MixerBusPanner | — | — |
> | 18 | MixerBusFader | — | — |
> | 19 | Automator | nameOfPropertyBeingAutomated = pitch | automationCurves → №27 AutomationCurve |
> | 20 | RandomizerModulator | nameOfPropertyBeingModulated = startOffset · amount = 100 | — |
> | 21 | FadeCurve | — | startPoint → №28 AutomationPoint · endPoint → №29 AutomationPoint |
> | 22 | MixerBusEffectChain | — | effects → №30 MixerBusFader |
> | 23 | MixerBusPanner | — | — |
> | 24 | MixerBusFader | — | — |
> | 25 | ProxyEffect | inputFormat = 0 | preset → FMOD Spatializer |
> | 26 | ProxyEffect | inputFormat = 2 | preset → Reverb Send |
> | 27 | AutomationCurve | — | parameter → Speed / GameParameter · automationPoints → №31 AutomationPoint, №32 AutomationPoint |
> | 28 | AutomationPoint | position = 0 · value = 0 · curveShape = -0.2547189 | — |
> | 29 | AutomationPoint | position = 5 · value = 1 | — |
> | 30 | MixerBusFader | — | — |
> | 31 | AutomationPoint | position = 8 · value = 2.5 | — |
> | 32 | AutomationPoint | position = 0.5 · value = 0 | — |

## Wooden Collision

Путь `event:/Interactables/Wooden Collision` · GUID `{be6203d8-c8d8-41c5-8ce6-bce0de95807b}`

| Связь | Значение |
|---|---|
| Банк | SFX |
| Основной выход | Objects → SFX → Master Bus |
| Дорожки | Collision |
| Прямые ссылки на пресеты параметров | GameParameter |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Interactables/wooden_collision_1_dry_dull.ogg`, `Interactables/wooden_collision_2_dry_dull.ogg`, `Interactables/wooden_collision_3_dry_dull.ogg`, `Interactables/wooden_collision_small_dry_dull.ogg`.

Состав документа по классам объектов: AutomationCurve × 2, AutomationPoint × 4, AutomationTrack × 2, Automator × 2, DistortionEffect × 1, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 1, EventMixerMaster × 1, GroupTrack × 1, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 3, MixerBusFader × 3, MixerBusPanner × 3, MixerInput × 1, MultiSound × 1, MultibandEqEffect × 1, ParameterProxy × 1, ProxyEffect × 1, RandomizerModulator × 1, SingleSound × 4, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (39)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Wooden Collision · outputFormat = 2 | folder → Interactables · tags → MasterTagFolder / async, MasterTagFolder / automation, MasterTagFolder / multi-instrument, MasterTagFolder / one-shot, MasterTagFolder / parameter, MasterTagFolder / random-modulator, MasterTagFolder / send, MasterTagFolder / single-instrument, MasterTagFolder / spatializer · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack · timeline → №8 Timeline · parameters → №9 ParameterProxy · banks → SFX |
> | 2 | EventMixer | — | masterBus → №10 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №10 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №11 MixerBusEffectChain · panner → №12 MixerBusPanner · output → Objects |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | automationTracks → №13 AutomationTrack, №14 AutomationTrack · modules → №15 MultiSound, №16 SingleSound · mixerGroup → №17 Collision |
> | 8 | Timeline | isProxyEnabled = false | — |
> | 9 | ParameterProxy | — | modules → №15 MultiSound, №16 SingleSound · preset → Speed / GameParameter |
> | 10 | EventMixerMaster | volume = -3 | modulators → №18 RandomizerModulator · effectChain → №19 MixerBusEffectChain · panner → №20 MixerBusPanner · mixer → №2 EventMixer |
> | 11 | MixerBusEffectChain | — | effects → №21 MixerBusFader |
> | 12 | MixerBusPanner | — | — |
> | 13 | AutomationTrack | — | automator → №32 Automator |
> | 14 | AutomationTrack | — | automator → №33 Automator |
> | 15 | MultiSound | start = 2.5 · length = 5.5 | sounds → №22 SingleSound, №23 SingleSound, №24 SingleSound |
> | 16 | SingleSound | length = 2.5 | audioFile → Interactables/wooden_collision_small_dry_dull.ogg |
> | 17 | EventMixerGroup | name = Collision | effectChain → №25 MixerBusEffectChain · panner → №26 MixerBusPanner · output → №10 EventMixerMaster |
> | 18 | RandomizerModulator | nameOfPropertyBeingModulated = pitch · amount = 4.16666698 | — |
> | 19 | MixerBusEffectChain | — | effects → №27 MixerBusFader, №28 ProxyEffect |
> | 20 | MixerBusPanner | — | — |
> | 21 | MixerBusFader | — | — |
> | 22 | SingleSound | — | audioFile → Interactables/wooden_collision_1_dry_dull.ogg |
> | 23 | SingleSound | — | audioFile → Interactables/wooden_collision_2_dry_dull.ogg |
> | 24 | SingleSound | — | audioFile → Interactables/wooden_collision_3_dry_dull.ogg |
> | 25 | MixerBusEffectChain | — | effects → №29 MixerBusFader, №30 DistortionEffect, №31 MultibandEqEffect |
> | 26 | MixerBusPanner | — | — |
> | 27 | MixerBusFader | — | — |
> | 28 | ProxyEffect | inputFormat = 1 | preset → FMOD Spatializer |
> | 29 | MixerBusFader | — | — |
> | 30 | DistortionEffect | — | automators → №32 Automator |
> | 31 | MultibandEqEffect | frequencyA = 22000 | automators → №33 Automator |
> | 32 | Automator | nameOfPropertyBeingAutomated = level | automationCurves → №34 AutomationCurve |
> | 33 | Automator | nameOfPropertyBeingAutomated = frequencyA | automationCurves → №35 AutomationCurve |
> | 34 | AutomationCurve | — | parameter → Speed / GameParameter · automationPoints → №36 AutomationPoint, №37 AutomationPoint |
> | 35 | AutomationCurve | — | parameter → Speed / GameParameter · automationPoints → №38 AutomationPoint, №39 AutomationPoint |
> | 36 | AutomationPoint | position = 4 · value = 0.499000013 | — |
> | 37 | AutomationPoint | position = 0 · value = 0 | — |
> | 38 | AutomationPoint | position = 8 · value = 22000 | — |
> | 39 | AutomationPoint | position = 0 · value = 700 · curveShape = -0.557812154 | — |
