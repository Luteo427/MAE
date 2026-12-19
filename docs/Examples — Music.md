# Examples — Music

[[08 Анатомия Examples]] · [[02 События и инструменты]]

## Level 01

Путь `event:/Music/Level 01` · GUID `{74bbba7c-76e8-488c-9cf9-67f000df1ffd}`

| Связь | Значение |
|---|---|
| Банк | Music |
| Основной выход | Music → Master Bus |
| Дорожки | Drone, Chords, Sting |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Music/music_lvl_01_bleep_a.ogg`, `Music/music_lvl_01_bleep_c.ogg`, `Music/music_lvl_01_drone_loop.ogg`, `Music/music_lvl_01_pad_chords.ogg`.

Состав документа по классам объектов: ADSRModulator × 1, AutomationCurve × 1, AutomationPoint × 8, AutomationTrack × 1, Automator × 1, DistortionEffect × 1, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 3, EventMixerMaster × 1, FadeCurve × 3, GroupTrack × 3, LoopRegion × 2, MarkerTrack × 2, MasterTrack × 1, MixerBusEffectChain × 5, MixerBusFader × 5, MixerBusPanner × 5, MixerInput × 1, ParameterCondition × 4, SingleSound × 5, TempoMarker × 1, Timeline × 1, TransitionRegion × 1.

> [!info]- Объекты, свойства и связи в XML (59)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Level 01 · outputFormat = 1 | folder → Music · tags → MasterTagFolder / ahdsr-modulator, MasterTagFolder / async, MasterTagFolder / automation, MasterTagFolder / destination-marker, MasterTagFolder / fade, MasterTagFolder / loop-region, MasterTagFolder / parameter, MasterTagFolder / parameter-condition, MasterTagFolder / persistent, MasterTagFolder / quantization, MasterTagFolder / single-instrument, MasterTagFolder / tempo-marker, MasterTagFolder / transition-region · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack, №7 MarkerTrack · groupTracks → №8 GroupTrack, №9 GroupTrack, №10 GroupTrack · timeline → №11 Timeline · banks → Music |
> | 2 | EventMixer | — | masterBus → №12 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №12 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №13 MixerBusEffectChain · panner → №14 MixerBusPanner · output → Music |
> | 5 | EventAutomatableProperties | isPersistent = true | — |
> | 6 | MarkerTrack | — | — |
> | 7 | MarkerTrack | — | — |
> | 8 | GroupTrack | — | modules → №15 SingleSound · mixerGroup → №16 Drone |
> | 9 | GroupTrack | — | automationTracks → №17 AutomationTrack · modules → №18 SingleSound, №19 SingleSound · mixerGroup → №20 Chords |
> | 10 | GroupTrack | — | modules → №21 SingleSound, №22 SingleSound · mixerGroup → №23 Sting |
> | 11 | Timeline | — | modules → №18 SingleSound, №15 SingleSound, №21 SingleSound, №22 SingleSound, №19 SingleSound · markers → №24 Start, №25 TransitionRegion, №26 TempoMarker, №27 LoopRegion |
> | 12 | EventMixerMaster | — | modulators → №28 ADSRModulator · effectChain → №29 MixerBusEffectChain · panner → №30 MixerBusPanner · mixer → №2 EventMixer |
> | 13 | MixerBusEffectChain | — | effects → №31 MixerBusFader |
> | 14 | MixerBusPanner | — | — |
> | 15 | SingleSound | length = 54.339624999999998 · voiceStealing = 3 · looping = true | fadeInCurve → №32 FadeCurve · audioFile → Music/music_lvl_01_drone_loop.ogg |
> | 16 | EventMixerGroup | name = Drone | effectChain → №33 MixerBusEffectChain · panner → №34 MixerBusPanner · output → №12 EventMixerMaster |
> | 17 | AutomationTrack | — | automator → №37 Automator |
> | 18 | SingleSound | start = 18.113199999999999 · length = 36.226416666666665 · voiceStealing = 3 · looping = true | fadeInCurve → №35 FadeCurve · audioFile → Music/music_lvl_01_pad_chords.ogg |
> | 19 | SingleSound | start = 9.0565999999999995 · length = 14.150906510399414 · voiceStealing = 3 · looping = true | fadeOutCurve → №36 FadeCurve · audioFile → Music/music_lvl_01_pad_chords.ogg |
> | 20 | EventMixerGroup | name = Chords | automators → №37 Automator · effectChain → №38 MixerBusEffectChain · panner → №39 MixerBusPanner · output → №12 EventMixerMaster |
> | 21 | SingleSound | isAsync = true · start = 18.113199999999999 · length = 18.113199999999999 · quantizationInterval = 5 · voiceStealing = 3 | triggerConditions → №40 ParameterCondition · audioFile → Music/music_lvl_01_bleep_c.ogg |
> | 22 | SingleSound | isAsync = true · start = 36.226399999999998 · length = 18.113199999999996 · quantizationInterval = 5 · voiceStealing = 3 | triggerConditions → №41 ParameterCondition · audioFile → Music/music_lvl_01_bleep_a.ogg |
> | 23 | EventMixerGroup | name = Sting | effectChain → №42 MixerBusEffectChain · panner → №43 MixerBusPanner · output → №12 EventMixerMaster |
> | 24 | LoopRegion | position = 2.2641509433962264 · length = 4.5283018867924536 · name = Start | timeline → №11 Timeline · markerTrack → №7 MarkerTrack · triggerConditions → №44 ParameterCondition |
> | 25 | TransitionRegion | position = 18.113199999999999 · length = 36.226399999999998 · quantizationInterval = 1 | timeline → №11 Timeline · markerTrack → №7 MarkerTrack · destination → №24 Start · triggerConditions → №45 ParameterCondition |
> | 26 | TempoMarker | position = 0 · tempo = 106 | timeline → №11 Timeline · markerTrack → №6 MarkerTrack |
> | 27 | LoopRegion | position = 27.169799999999995 · length = 27.169799999999999 | timeline → №11 Timeline · markerTrack → №6 MarkerTrack |
> | 28 | ADSRModulator | nameOfPropertyBeingModulated = volume · attackTime = 0 · releaseTime = 2264 · finalValue = -80 | — |
> | 29 | MixerBusEffectChain | — | effects → №46 MixerBusFader |
> | 30 | MixerBusPanner | — | — |
> | 31 | MixerBusFader | — | — |
> | 32 | FadeCurve | — | startPoint → №47 AutomationPoint · endPoint → №48 AutomationPoint |
> | 33 | MixerBusEffectChain | — | effects → №49 MixerBusFader, №50 DistortionEffect |
> | 34 | MixerBusPanner | — | — |
> | 35 | FadeCurve | — | startPoint → №51 AutomationPoint · endPoint → №52 AutomationPoint · relatedModule → №19 SingleSound |
> | 36 | FadeCurve | — | startPoint → №53 AutomationPoint · endPoint → №54 AutomationPoint · relatedModule → №18 SingleSound |
> | 37 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №55 AutomationCurve |
> | 38 | MixerBusEffectChain | — | effects → №56 MixerBusFader |
> | 39 | MixerBusPanner | — | — |
> | 40 | ParameterCondition | minimum = 1 · maximum = 1 | parameter → Stinger / GameParameter |
> | 41 | ParameterCondition | minimum = 1 · maximum = 1 | parameter → Stinger / GameParameter |
> | 42 | MixerBusEffectChain | — | effects → №57 MixerBusFader |
> | 43 | MixerBusPanner | — | — |
> | 44 | ParameterCondition | minimum = 0 · maximum = 0 | parameter → Progression / GameParameter |
> | 45 | ParameterCondition | minimum = 0 · maximum = 0 | parameter → Progression / GameParameter |
> | 46 | MixerBusFader | — | — |
> | 47 | AutomationPoint | position = 0 · value = 0 · curveShape = -0.2547189 | — |
> | 48 | AutomationPoint | position = 2.2641509433962264 · value = 1 | — |
> | 49 | MixerBusFader | — | — |
> | 50 | DistortionEffect | — | — |
> | 51 | AutomationPoint | position = 18.113199999999999 · value = 0 · curveShape = -0.254718989 | — |
> | 52 | AutomationPoint | position = 23.207506510399412 · value = 1 | — |
> | 53 | AutomationPoint | position = 18.113199999999999 · value = 1 · curveShape = 0.254718989 | — |
> | 54 | AutomationPoint | position = 23.207506510399412 · value = 0 | — |
> | 55 | AutomationCurve | — | parameter → №11 Timeline · automationPoints → №58 AutomationPoint, №59 AutomationPoint |
> | 56 | MixerBusFader | — | — |
> | 57 | MixerBusFader | — | — |
> | 58 | AutomationPoint | position = 23.207499999999996 · value = -5.49999619 | — |
> | 59 | AutomationPoint | position = 9.0565999999999995 · value = -80 · curveShape = -0.442227989 | — |

## Level 02

Путь `event:/Music/Level 02` · GUID `{c7f946fd-d695-499b-a820-752799c4921d}`

| Связь | Значение |
|---|---|
| Банк | Music |
| Основной выход | Music → Master Bus |
| Дорожки | Layer 1, Layer 2, Layer 3, Layer 4 |
| Прямые ссылки на пресеты параметров | — |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Music/music_lvl_02_electronic_layer_01.ogg`, `Music/music_lvl_02_electronic_layer_02.ogg`, `Music/music_lvl_02_electronic_layer_03.ogg`, `Music/music_lvl_02_electronic_layer_04.ogg`, `Music/music_lvl_02_orchestra_layer_01.ogg`, `Music/music_lvl_02_orchestra_layer_02.ogg`, `Music/music_lvl_02_orchestra_layer_03.ogg`, `Music/music_lvl_02_orchestra_layer_04.ogg`.

Состав документа по классам объектов: AutomationCurve × 4, AutomationPoint × 13, AutomationTrack × 4, Automator × 4, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 4, EventMixerMaster × 1, EventMixerReturn × 1, GroupTrack × 4, LoopRegion × 1, MarkerTrack × 2, MasterTrack × 1, MixerBusEffectChain × 7, MixerBusFader × 7, MixerBusPanner × 7, MixerInput × 1, MixerSend × 1, MultiSound × 4, PlayPercentage × 4, ReturnTrack × 1, SFXReverbEffect × 1, SingleSound × 8, TempoMarker × 1, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (85)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Level 02 · outputFormat = 1 | folder → Music · tags → MasterTagFolder / automation, MasterTagFolder / loop-region, MasterTagFolder / multi-instrument, MasterTagFolder / parameter, MasterTagFolder / persistent, MasterTagFolder / send, MasterTagFolder / tempo-marker · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack, №7 MarkerTrack · groupTracks → №8 GroupTrack, №9 GroupTrack, №10 GroupTrack, №11 GroupTrack · returnTracks → №12 ReturnTrack · timeline → №13 Timeline · banks → Music |
> | 2 | EventMixer | — | masterBus → №14 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №14 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №15 MixerBusEffectChain · panner → №16 MixerBusPanner · output → Music |
> | 5 | EventAutomatableProperties | isPersistent = true | — |
> | 6 | MarkerTrack | — | — |
> | 7 | MarkerTrack | — | — |
> | 8 | GroupTrack | streaming = true | automationTracks → №17 AutomationTrack · modules → №18 MultiSound · mixerGroup → №19 Layer 1 |
> | 9 | GroupTrack | streaming = true | automationTracks → №20 AutomationTrack · modules → №21 MultiSound · mixerGroup → №22 Layer 2 |
> | 10 | GroupTrack | streaming = true | automationTracks → №23 AutomationTrack · modules → №24 MultiSound · mixerGroup → №25 Layer 3 |
> | 11 | GroupTrack | streaming = true | automationTracks → №26 AutomationTrack · modules → №27 MultiSound · mixerGroup → №28 Layer 4 |
> | 12 | ReturnTrack | — | mixerReturn → №29 Reverb |
> | 13 | Timeline | — | modules → №24 MultiSound, №27 MultiSound, №21 MultiSound, №18 MultiSound · markers → №30 TempoMarker, №31 LoopRegion |
> | 14 | EventMixerMaster | — | effectChain → №32 MixerBusEffectChain · panner → №33 MixerBusPanner · mixer → №2 EventMixer |
> | 15 | MixerBusEffectChain | — | effects → №34 MixerBusFader |
> | 16 | MixerBusPanner | — | — |
> | 17 | AutomationTrack | — | automator → №71 Automator |
> | 18 | MultiSound | length = 56.8888888888889 · voiceStealing = 3 | sounds → №35 SingleSound, №36 SingleSound · playPercentages → №37 PlayPercentage |
> | 19 | EventMixerGroup | name = Layer 1 | effectChain → №38 MixerBusEffectChain · panner → №39 MixerBusPanner · output → №14 EventMixerMaster |
> | 20 | AutomationTrack | — | automator → №43 Automator |
> | 21 | MultiSound | length = 56.8888888888889 · voiceStealing = 3 | sounds → №40 SingleSound, №41 SingleSound · playPercentages → №42 PlayPercentage |
> | 22 | EventMixerGroup | name = Layer 2 | automators → №43 Automator · effectChain → №44 MixerBusEffectChain · panner → №45 MixerBusPanner · output → №14 EventMixerMaster |
> | 23 | AutomationTrack | — | automator → №49 Automator |
> | 24 | MultiSound | length = 56.8888888888889 · voiceStealing = 3 | sounds → №46 SingleSound, №47 SingleSound · playPercentages → №48 PlayPercentage |
> | 25 | EventMixerGroup | name = Layer 3 | automators → №49 Automator · effectChain → №50 MixerBusEffectChain · panner → №51 MixerBusPanner · output → №14 EventMixerMaster |
> | 26 | AutomationTrack | — | automator → №55 Automator |
> | 27 | MultiSound | length = 56.8888888888889 · voiceStealing = 3 | sounds → №52 SingleSound, №53 SingleSound · playPercentages → №54 PlayPercentage |
> | 28 | EventMixerGroup | name = Layer 4 | automators → №55 Automator · effectChain → №56 MixerBusEffectChain · panner → №57 MixerBusPanner · output → №14 EventMixerMaster |
> | 29 | EventMixerReturn | name = Reverb | effectChain → №58 MixerBusEffectChain · panner → №59 MixerBusPanner · output → №14 EventMixerMaster |
> | 30 | TempoMarker | position = 0 · tempo = 135 | timeline → №13 Timeline · markerTrack → №6 MarkerTrack |
> | 31 | LoopRegion | position = 0 · length = 56.888909722222202 | timeline → №13 Timeline · markerTrack → №7 MarkerTrack |
> | 32 | MixerBusEffectChain | — | effects → №60 MixerBusFader |
> | 33 | MixerBusPanner | — | — |
> | 34 | MixerBusFader | — | — |
> | 35 | SingleSound | voiceStealing = 3 · volume = 10 | audioFile → Music/music_lvl_02_electronic_layer_01.ogg |
> | 36 | SingleSound | voiceStealing = 3 · volume = -4 | audioFile → Music/music_lvl_02_orchestra_layer_01.ogg |
> | 37 | PlayPercentage | percentage = 60 | sound → №35 SingleSound |
> | 38 | MixerBusEffectChain | — | effects → №61 MixerBusFader, №62 MixerSend |
> | 39 | MixerBusPanner | — | — |
> | 40 | SingleSound | voiceStealing = 3 · volume = -4 | audioFile → Music/music_lvl_02_electronic_layer_02.ogg |
> | 41 | SingleSound | voiceStealing = 3 | audioFile → Music/music_lvl_02_orchestra_layer_02.ogg |
> | 42 | PlayPercentage | percentage = 60 | sound → №41 SingleSound |
> | 43 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №63 AutomationCurve |
> | 44 | MixerBusEffectChain | — | effects → №64 MixerBusFader |
> | 45 | MixerBusPanner | — | — |
> | 46 | SingleSound | voiceStealing = 3 | audioFile → Music/music_lvl_02_orchestra_layer_03.ogg |
> | 47 | SingleSound | voiceStealing = 3 | audioFile → Music/music_lvl_02_electronic_layer_03.ogg |
> | 48 | PlayPercentage | percentage = 60 | sound → №46 SingleSound |
> | 49 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №65 AutomationCurve |
> | 50 | MixerBusEffectChain | — | effects → №66 MixerBusFader |
> | 51 | MixerBusPanner | — | — |
> | 52 | SingleSound | — | audioFile → Music/music_lvl_02_orchestra_layer_04.ogg |
> | 53 | SingleSound | — | audioFile → Music/music_lvl_02_electronic_layer_04.ogg |
> | 54 | PlayPercentage | percentage = 60 | sound → №53 SingleSound |
> | 55 | Automator | nameOfPropertyBeingAutomated = volume | automationCurves → №67 AutomationCurve |
> | 56 | MixerBusEffectChain | — | effects → №68 MixerBusFader |
> | 57 | MixerBusPanner | — | — |
> | 58 | MixerBusEffectChain | — | effects → №69 MixerBusFader, №70 SFXReverbEffect |
> | 59 | MixerBusPanner | — | — |
> | 60 | MixerBusFader | — | — |
> | 61 | MixerBusFader | — | — |
> | 62 | MixerSend | inputFormat = 1 | automators → №71 Automator · mixerReturn → №29 Reverb |
> | 63 | AutomationCurve | — | parameter → Area / GameParameter · automationPoints → №72 AutomationPoint, №73 AutomationPoint, №74 AutomationPoint, №75 AutomationPoint |
> | 64 | MixerBusFader | — | — |
> | 65 | AutomationCurve | — | parameter → Area / GameParameter · automationPoints → №76 AutomationPoint, №77 AutomationPoint, №78 AutomationPoint, №79 AutomationPoint |
> | 66 | MixerBusFader | — | — |
> | 67 | AutomationCurve | — | parameter → Area / GameParameter · automationPoints → №80 AutomationPoint, №81 AutomationPoint, №82 AutomationPoint |
> | 68 | MixerBusFader | — | — |
> | 69 | MixerBusFader | — | — |
> | 70 | SFXReverbEffect | decayTime = 2900 · earlyDelay = 46 · dryLevel = -80 | — |
> | 71 | Automator | nameOfPropertyBeingAutomated = level | automationCurves → №83 AutomationCurve |
> | 72 | AutomationPoint | position = 60 · value = -80 | — |
> | 73 | AutomationPoint | position = 25 · value = -0.173912004 | — |
> | 74 | AutomationPoint | position = 53.154400000000003 · value = -0.173914 · curveShape = 0.698412001 | — |
> | 75 | AutomationPoint | position = 10 · value = -80 · curveShape = -0.393972009 | — |
> | 76 | AutomationPoint | position = 60 · value = -80 | — |
> | 77 | AutomationPoint | position = 30 · value = -80 · curveShape = -0.375405997 | — |
> | 78 | AutomationPoint | position = 55.033000000000001 · value = -0.173912004 · curveShape = 0.534017026 | — |
> | 79 | AutomationPoint | position = 40 · value = -0.173914 | — |
> | 80 | AutomationPoint | position = 80 · value = 0 | — |
> | 81 | AutomationPoint | position = 60 · value = 0 | — |
> | 82 | AutomationPoint | position = 55 · value = -80 · curveShape = -0.57318002 | — |
> | 83 | AutomationCurve | — | parameter → Area / GameParameter · automationPoints → №84 AutomationPoint, №85 AutomationPoint |
> | 84 | AutomationPoint | position = 15 · value = -80 | — |
> | 85 | AutomationPoint | position = 0 · value = -5.82608986 · curveShape = 0.291016012 | — |

## Level 03

Путь `event:/Music/Level 03` · GUID `{ec16145a-3712-4b1c-9944-ce26875a548b}`

| Связь | Значение |
|---|---|
| Банк | Music |
| Основной выход | Music → Master Bus |
| Дорожки | Music, Transition, Stingers |
| Прямые ссылки на пресеты параметров | GameParameter |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Music/music_lvl_03_doma_east_theme_bpm_140.ogg`, `Music/music_lvl_03_east_high_pre_rest_re.ogg`, `Music/music_lvl_03_east_low_mid_re.ogg`, `Music/music_lvl_03_east_mid_high_re.ogg`, `Music/music_lvl_03_east_pre_rest_re.ogg`, `Music/music_lvl_03_east_rest_low_re.ogg`, `Music/music_lvl_03_sting_high_01.ogg`, `Music/music_lvl_03_sting_high_02.ogg`.

Состав документа по классам объектов: AutomationPoint × 20, CompressorEffect × 1, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 3, EventMixerMaster × 1, GroupTrack × 3, LoopRegion × 4, MarkerTrack × 5, MasterTrack × 1, MixerBusEffectChain × 5, MixerBusFader × 5, MixerBusPanner × 5, MixerInput × 1, MultiSound × 1, NamedMarker × 1, ParameterCondition × 6, ParameterProxy × 1, Sidechain × 1, SingleSound × 8, TempoMarker × 1, Timeline × 1, TransitionDestinationFadeInCurve × 5, TransitionDestinationSound × 15, TransitionRegion × 6, TransitionSourceFadeOutCurve × 5, TransitionSourceSound × 15, TransitionTimeline × 5.

> [!info]- Объекты, свойства и связи в XML (128)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Level 03 · outputFormat = 1 | folder → Music · tags → MasterTagFolder / async, MasterTagFolder / destination-marker, MasterTagFolder / discrete-parameter, MasterTagFolder / loop-region, MasterTagFolder / parameter, MasterTagFolder / parameter-condition, MasterTagFolder / persistent, MasterTagFolder / quantization, MasterTagFolder / sidechain-effect, MasterTagFolder / single-instrument, MasterTagFolder / tempo-marker, MasterTagFolder / track-routing, MasterTagFolder / transition-region, MasterTagFolder / transition-timeline · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack, №7 MarkerTrack, №8 MarkerTrack, №9 MarkerTrack, №10 MarkerTrack · groupTracks → №11 GroupTrack, №12 GroupTrack, №13 GroupTrack · timeline → №14 Timeline · parameters → №15 ParameterProxy · banks → Music |
> | 2 | EventMixer | — | masterBus → №16 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №16 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №17 MixerBusEffectChain · panner → №18 MixerBusPanner · output → Music |
> | 5 | EventAutomatableProperties | isPersistent = true | — |
> | 6 | MarkerTrack | — | — |
> | 7 | MarkerTrack | — | — |
> | 8 | MarkerTrack | — | — |
> | 9 | MarkerTrack | — | — |
> | 10 | MarkerTrack | — | — |
> | 11 | GroupTrack | streaming = true | modules → №19 TransitionDestinationSound, №20 TransitionDestinationSound, №21 TransitionSourceSound, №22 TransitionSourceSound, №23 TransitionDestinationSound, №24 SingleSound, №25 TransitionSourceSound, №26 TransitionDestinationSound, №27 TransitionDestinationSound, №28 TransitionSourceSound, №29 TransitionSourceSound · mixerGroup → №30 Music |
> | 12 | GroupTrack | — | modules → №31 TransitionDestinationSound, №32 SingleSound, №33 TransitionDestinationSound, №34 TransitionDestinationSound, №35 TransitionSourceSound, №36 SingleSound, №37 SingleSound, №38 TransitionSourceSound, №39 TransitionDestinationSound, №40 TransitionSourceSound, №41 SingleSound, №42 TransitionSourceSound, №43 TransitionDestinationSound, №44 TransitionSourceSound, №45 SingleSound · mixerGroup → №46 Transition |
> | 13 | GroupTrack | — | modules → №47 TransitionDestinationSound, №48 TransitionSourceSound, №49 TransitionDestinationSound, №50 TransitionSourceSound, №51 TransitionDestinationSound, №52 TransitionSourceSound, №53 TransitionSourceSound, №54 TransitionSourceSound, №55 TransitionDestinationSound, №56 TransitionDestinationSound, №57 MultiSound · mixerGroup → №58 Stingers |
> | 14 | Timeline | — | modules → №24 SingleSound · markers → №59 High, №60 Mid, №61 TransitionRegion, №62 TempoMarker, №63 TransitionRegion, №64 TransitionRegion, №65 Rest, №66 End, №67 TransitionRegion, №68 Low, №69 TransitionRegion, №70 TransitionRegion |
> | 15 | ParameterProxy | — | modules → №57 MultiSound · preset → Stinger / GameParameter |
> | 16 | EventMixerMaster | — | effectChain → №71 MixerBusEffectChain · panner → №72 MixerBusPanner · mixer → №2 EventMixer |
> | 17 | MixerBusEffectChain | — | effects → №73 MixerBusFader |
> | 18 | MixerBusPanner | — | — |
> | 19 | TransitionDestinationSound | isAsync = true · length = 3.4285714285714284 · voiceStealing = 3 | fadeInCurve → №74 TransitionDestinationFadeInCurve |
> | 20 | TransitionDestinationSound | isAsync = true · length = 3.4285714285714284 · voiceStealing = 3 | fadeInCurve → №75 TransitionDestinationFadeInCurve |
> | 21 | TransitionSourceSound | isAsync = true · length = 3.4285714285714284 · voiceStealing = 3 | fadeOutCurve → №76 TransitionSourceFadeOutCurve |
> | 22 | TransitionSourceSound | isAsync = true · length = 3.4285714285714284 · voiceStealing = 3 | fadeOutCurve → №77 TransitionSourceFadeOutCurve |
> | 23 | TransitionDestinationSound | isAsync = true · length = 3.4285714285714279 · voiceStealing = 3 | fadeInCurve → №78 TransitionDestinationFadeInCurve |
> | 24 | SingleSound | length = 150.85732426303855 · voiceStealing = 3 | audioFile → Music/music_lvl_03_doma_east_theme_bpm_140.ogg |
> | 25 | TransitionSourceSound | isAsync = true · length = 3.4285714285714284 · voiceStealing = 3 | fadeOutCurve → №79 TransitionSourceFadeOutCurve |
> | 26 | TransitionDestinationSound | isAsync = true · length = 3.4285714285714284 · voiceStealing = 3 | fadeInCurve → №80 TransitionDestinationFadeInCurve |
> | 27 | TransitionDestinationSound | isAsync = true · length = 3.4285714285714284 · voiceStealing = 3 | fadeInCurve → №81 TransitionDestinationFadeInCurve |
> | 28 | TransitionSourceSound | isAsync = true · length = 3.4285714285714284 · voiceStealing = 3 | fadeOutCurve → №82 TransitionSourceFadeOutCurve |
> | 29 | TransitionSourceSound | isAsync = true · length = 3.4285714285714279 · voiceStealing = 3 | fadeOutCurve → №83 TransitionSourceFadeOutCurve |
> | 30 | EventMixerGroup | name = Music | effectChain → №84 MixerBusEffectChain · panner → №85 MixerBusPanner · output → №16 EventMixerMaster |
> | 31 | TransitionDestinationSound | isAsync = true · start = 3.4285714285714284 · length = 0 · voiceStealing = 3 | — |
> | 32 | SingleSound | length = 3.4285714285714284 · voiceStealing = 3 · looping = true | audioFile → Music/music_lvl_03_east_high_pre_rest_re.ogg |
> | 33 | TransitionDestinationSound | isAsync = true · start = 3.4285714285714284 · length = 0 · voiceStealing = 3 | — |
> | 34 | TransitionDestinationSound | isAsync = true · start = 3.4285714285714284 · length = 0 · voiceStealing = 3 | — |
> | 35 | TransitionSourceSound | isAsync = true · length = 0 · voiceStealing = 3 | — |
> | 36 | SingleSound | length = 3.4286394557823101 · voiceStealing = 3 · looping = true | audioFile → Music/music_lvl_03_east_pre_rest_re.ogg |
> | 37 | SingleSound | length = 3.4285714285714284 · voiceStealing = 3 · looping = true | audioFile → Music/music_lvl_03_east_mid_high_re.ogg |
> | 38 | TransitionSourceSound | isAsync = true · length = 0 · voiceStealing = 3 | — |
> | 39 | TransitionDestinationSound | isAsync = true · start = 3.4285714285714279 · length = 0 · voiceStealing = 3 | — |
> | 40 | TransitionSourceSound | isAsync = true · length = 0 · voiceStealing = 3 | — |
> | 41 | SingleSound | length = 3.4286394557823101 · voiceStealing = 3 · looping = true | audioFile → Music/music_lvl_03_east_rest_low_re.ogg |
> | 42 | TransitionSourceSound | isAsync = true · length = 0 · voiceStealing = 3 | — |
> | 43 | TransitionDestinationSound | isAsync = true · start = 3.4285714285714284 · length = 0 · voiceStealing = 3 | — |
> | 44 | TransitionSourceSound | isAsync = true · length = 0 · voiceStealing = 3 | — |
> | 45 | SingleSound | length = 3.4286394557823101 · voiceStealing = 3 · looping = true | audioFile → Music/music_lvl_03_east_low_mid_re.ogg |
> | 46 | EventMixerGroup | name = Transition | effectChain → №86 MixerBusEffectChain · panner → №87 MixerBusPanner · output → №30 Music |
> | 47 | TransitionDestinationSound | start = 3.4285714285714284 · length = 0 | — |
> | 48 | TransitionSourceSound | length = 0 | — |
> | 49 | TransitionDestinationSound | start = 3.4285714285714284 · length = 0 | — |
> | 50 | TransitionSourceSound | length = 0 | — |
> | 51 | TransitionDestinationSound | start = 3.4285714285714284 · length = 0 | — |
> | 52 | TransitionSourceSound | length = 0 | — |
> | 53 | TransitionSourceSound | length = 0 | — |
> | 54 | TransitionSourceSound | length = 0 | — |
> | 55 | TransitionDestinationSound | start = 3.4285714285714279 · length = 0 | — |
> | 56 | TransitionDestinationSound | start = 3.4285714285714284 · length = 0 | — |
> | 57 | MultiSound | start = 0.5 · length = 0.5 · voiceStealing = 3 · maxVoices = 1 · playlistMode = 2 | sounds → №88 SingleSound, №89 SingleSound |
> | 58 | EventMixerGroup | name = Stingers | effectChain → №90 MixerBusEffectChain · panner → №91 MixerBusPanner · output → №16 EventMixerMaster |
> | 59 | LoopRegion | position = 99.428571428571416 · length = 48 · name = High | timeline → №14 Timeline · markerTrack → №7 MarkerTrack |
> | 60 | LoopRegion | position = 51.428571428571423 · length = 48 · name = Mid | timeline → №14 Timeline · markerTrack → №7 MarkerTrack |
> | 61 | TransitionRegion | position = 12 · length = 39.428571428571423 · quantizationInterval = 2 | timeline → №14 Timeline · markerTrack → №8 MarkerTrack · transitionTimeline → №92 TransitionTimeline · destination → №60 Mid · triggerConditions → №93 ParameterCondition |
> | 62 | TempoMarker | position = 0 · tempo = 140 | timeline → №14 Timeline · markerTrack → №6 MarkerTrack |
> | 63 | TransitionRegion | position = 99.428571428571416 · length = 44.571428571428584 · quantizationInterval = 2 | timeline → №14 Timeline · markerTrack → №9 MarkerTrack · transitionTimeline → №94 TransitionTimeline · destination → №60 Mid · triggerConditions → №95 ParameterCondition |
> | 64 | TransitionRegion | position = 51.428571428571423 · length = 47.999999999999993 · quantizationInterval = 2 | timeline → №14 Timeline · markerTrack → №8 MarkerTrack · transitionTimeline → №96 TransitionTimeline · destination → №68 Low · triggerConditions → №97 ParameterCondition |
> | 65 | LoopRegion | position = 0 · length = 12 · name = Rest | timeline → №14 Timeline · markerTrack → №7 MarkerTrack |
> | 66 | NamedMarker | position = 147.42857142857142 · name = End | timeline → №14 Timeline · markerTrack → №7 MarkerTrack |
> | 67 | TransitionRegion | position = 0 · length = 12 · quantizationInterval = 2 | timeline → №14 Timeline · markerTrack → №8 MarkerTrack · transitionTimeline → №98 TransitionTimeline · destination → №68 Low · triggerConditions → №99 ParameterCondition |
> | 68 | LoopRegion | position = 12 · length = 39.428571428571423 · name = Low | timeline → №14 Timeline · markerTrack → №7 MarkerTrack |
> | 69 | TransitionRegion | position = 51.428571428571423 · length = 47.999999999999993 · quantizationInterval = 2 | timeline → №14 Timeline · markerTrack → №9 MarkerTrack · transitionTimeline → №100 TransitionTimeline · destination → №59 High · triggerConditions → №101 ParameterCondition |
> | 70 | TransitionRegion | position = 51.428571428571423 · length = 96 · quantizationInterval = 2 | timeline → №14 Timeline · markerTrack → №10 MarkerTrack · destination → №66 End · triggerConditions → №102 ParameterCondition |
> | 71 | MixerBusEffectChain | — | effects → №103 MixerBusFader |
> | 72 | MixerBusPanner | — | — |
> | 73 | MixerBusFader | — | — |
> | 74 | TransitionDestinationFadeInCurve | — | startPoint → №104 AutomationPoint · endPoint → №105 AutomationPoint · relatedModule → №28 TransitionSourceSound |
> | 75 | TransitionDestinationFadeInCurve | — | startPoint → №106 AutomationPoint · endPoint → №107 AutomationPoint · relatedModule → №25 TransitionSourceSound |
> | 76 | TransitionSourceFadeOutCurve | — | startPoint → №108 AutomationPoint · endPoint → №109 AutomationPoint · relatedModule → №27 TransitionDestinationSound |
> | 77 | TransitionSourceFadeOutCurve | — | startPoint → №110 AutomationPoint · endPoint → №111 AutomationPoint · relatedModule → №26 TransitionDestinationSound |
> | 78 | TransitionDestinationFadeInCurve | — | startPoint → №112 AutomationPoint · endPoint → №113 AutomationPoint · relatedModule → №29 TransitionSourceSound |
> | 79 | TransitionSourceFadeOutCurve | — | startPoint → №114 AutomationPoint · endPoint → №115 AutomationPoint · relatedModule → №20 TransitionDestinationSound |
> | 80 | TransitionDestinationFadeInCurve | — | startPoint → №116 AutomationPoint · endPoint → №117 AutomationPoint · relatedModule → №22 TransitionSourceSound |
> | 81 | TransitionDestinationFadeInCurve | — | startPoint → №118 AutomationPoint · endPoint → №119 AutomationPoint · relatedModule → №21 TransitionSourceSound |
> | 82 | TransitionSourceFadeOutCurve | — | startPoint → №120 AutomationPoint · endPoint → №121 AutomationPoint · relatedModule → №19 TransitionDestinationSound |
> | 83 | TransitionSourceFadeOutCurve | — | startPoint → №122 AutomationPoint · endPoint → №123 AutomationPoint · relatedModule → №23 TransitionDestinationSound |
> | 84 | MixerBusEffectChain | — | effects → №124 MixerBusFader, №125 CompressorEffect |
> | 85 | MixerBusPanner | — | — |
> | 86 | MixerBusEffectChain | — | effects → №126 MixerBusFader |
> | 87 | MixerBusPanner | — | — |
> | 88 | SingleSound | — | audioFile → Music/music_lvl_03_sting_high_01.ogg |
> | 89 | SingleSound | — | audioFile → Music/music_lvl_03_sting_high_02.ogg |
> | 90 | MixerBusEffectChain | — | effects → №127 MixerBusFader, №128 Sidechain |
> | 91 | MixerBusPanner | — | — |
> | 92 | TransitionTimeline | length = 3.4285714285714284 | modules → №20 TransitionDestinationSound, №51 TransitionDestinationSound, №40 TransitionSourceSound, №25 TransitionSourceSound, №52 TransitionSourceSound, №45 SingleSound, №43 TransitionDestinationSound |
> | 93 | ParameterCondition | minimum = 2 · maximum = 4 | parameter → Intensity / GameParameter |
> | 94 | TransitionTimeline | length = 3.4285714285714284 | modules → №47 TransitionDestinationSound, №32 SingleSound, №33 TransitionDestinationSound, №19 TransitionDestinationSound, №28 TransitionSourceSound, №54 TransitionSourceSound, №44 TransitionSourceSound |
> | 95 | ParameterCondition | minimum = 0 · maximum = 2 | parameter → Intensity / GameParameter |
> | 96 | TransitionTimeline | length = 3.4285714285714279 | modules → №48 TransitionSourceSound, №35 TransitionSourceSound, №36 SingleSound, №39 TransitionDestinationSound, №23 TransitionDestinationSound, №55 TransitionDestinationSound, №29 TransitionSourceSound |
> | 97 | ParameterCondition | minimum = 0 · maximum = 1 | parameter → Intensity / GameParameter |
> | 98 | TransitionTimeline | length = 3.4285714285714284 | modules → №31 TransitionDestinationSound, №41 SingleSound, №38 TransitionSourceSound, №22 TransitionSourceSound, №56 TransitionDestinationSound, №26 TransitionDestinationSound, №53 TransitionSourceSound |
> | 99 | ParameterCondition | minimum = 1 · maximum = 4 | parameter → Intensity / GameParameter |
> | 100 | TransitionTimeline | length = 3.4285714285714284 | modules → №34 TransitionDestinationSound, №49 TransitionDestinationSound, №50 TransitionSourceSound, №37 SingleSound, №21 TransitionSourceSound, №42 TransitionSourceSound, №27 TransitionDestinationSound |
> | 101 | ParameterCondition | minimum = 3 · maximum = 3 | parameter → Intensity / GameParameter |
> | 102 | ParameterCondition | minimum = 4 · maximum = 4 | parameter → Intensity / GameParameter |
> | 103 | MixerBusFader | — | — |
> | 104 | AutomationPoint | position = 0 · value = 0 · curveShape = -0.2547189 | — |
> | 105 | AutomationPoint | position = 3.4285714285714284 · value = 1 | — |
> | 106 | AutomationPoint | position = 0 · value = 0 · curveShape = -0.2547189 | — |
> | 107 | AutomationPoint | position = 3.4285714285714284 · value = 1 | — |
> | 108 | AutomationPoint | position = 0 · value = 1 · curveShape = 0.25471893 | — |
> | 109 | AutomationPoint | position = 3.4285714285714284 · value = 0 | — |
> | 110 | AutomationPoint | position = 0 · value = 1 · curveShape = 0.25471893 | — |
> | 111 | AutomationPoint | position = 3.4285714285714284 · value = 0 | — |
> | 112 | AutomationPoint | position = 0 · value = 0 · curveShape = -0.2547189 | — |
> | 113 | AutomationPoint | position = 3.4285714285714279 · value = 1 | — |
> | 114 | AutomationPoint | position = 0 · value = 1 · curveShape = 0.25471893 | — |
> | 115 | AutomationPoint | position = 3.4285714285714284 · value = 0 | — |
> | 116 | AutomationPoint | position = 0 · value = 0 · curveShape = -0.2547189 | — |
> | 117 | AutomationPoint | position = 3.4285714285714284 · value = 1 | — |
> | 118 | AutomationPoint | position = 0 · value = 0 · curveShape = -0.2547189 | — |
> | 119 | AutomationPoint | position = 3.4285714285714284 · value = 1 | — |
> | 120 | AutomationPoint | position = 0 · value = 1 · curveShape = 0.25471893 | — |
> | 121 | AutomationPoint | position = 3.4285714285714284 · value = 0 | — |
> | 122 | AutomationPoint | position = 0 · value = 1 · curveShape = 0.25471893 | — |
> | 123 | AutomationPoint | position = 3.4285714285714279 · value = 0 | — |
> | 124 | MixerBusFader | — | — |
> | 125 | CompressorEffect | threshold = -30 · attackTime = 100 · releaseTime = 500 | sidechains → №128 Sidechain |
> | 126 | MixerBusFader | — | — |
> | 127 | MixerBusFader | — | — |
> | 128 | Sidechain | — | — |

## Radio Station

Путь `event:/Music/Radio Station` · GUID `{b36aaf9f-2f14-4c45-8cf0-fc622a0ea38a}`

| Связь | Значение |
|---|---|
| Банк | Music |
| Основной выход | Objects → SFX → Master Bus |
| Дорожки | FM, Static |
| Прямые ссылки на пресеты параметров | GameParameter |

Прямые ссылки на исходные аудиофайлы внутри XML события: `Character/noise_short.ogg`, `Music/music_radio_station_hiphop_loop.ogg`, `Music/music_radio_station_lofi_loop.ogg`, `Music/music_radio_station_rock_loop.ogg`.

Состав документа по классам объектов: AutomationCurve × 2, AutomationPoint × 23, Automator × 2, Event × 1, EventAutomatableProperties × 1, EventMixer × 1, EventMixerGroup × 2, EventMixerMaster × 1, EventMixerReturn × 2, FadeCurve × 8, GroupTrack × 2, MarkerTrack × 1, MasterTrack × 1, MixerBusEffectChain × 6, MixerBusFader × 6, MixerBusPanner × 6, MixerInput × 1, MixerSend × 2, ObjectSpatialiserEffect × 1, ParameterProxy × 1, ProxyEffect × 1, ReturnTrack × 2, SingleSound × 5, Timeline × 1.

> [!info]- Объекты, свойства и связи в XML (79)
> Номера относятся к этому документу. Указаны явно сохранённые значения. Пустая ячейка означает отсутствие записи. Текст авторских комментариев опущен.
>
> | № | Класс | Значения | Цели связей |
> |---:|---|---|---|
> | 1 | Event | name = Radio Station · outputFormat = 1 | folder → Music · tags → MasterTagFolder / async, MasterTagFolder / automation, MasterTagFolder / fade, MasterTagFolder / loop-instrument, MasterTagFolder / parameter, MasterTagFolder / seek-speed, MasterTagFolder / send, MasterTagFolder / spatializer · mixer → №2 EventMixer · masterTrack → №3 MasterTrack · mixerInput → №4 MixerInput · automatableProperties → №5 EventAutomatableProperties · markerTracks → №6 MarkerTrack · groupTracks → №7 GroupTrack, №8 GroupTrack · returnTracks → №9 ReturnTrack, №10 ReturnTrack · timeline → №11 Timeline · parameters → №12 ParameterProxy · banks → Music |
> | 2 | EventMixer | — | masterBus → №13 EventMixerMaster |
> | 3 | MasterTrack | — | mixerGroup → №13 EventMixerMaster |
> | 4 | MixerInput | — | effectChain → №14 MixerBusEffectChain · panner → №15 MixerBusPanner · output → Objects |
> | 5 | EventAutomatableProperties | — | — |
> | 6 | MarkerTrack | — | — |
> | 7 | GroupTrack | — | modules → №16 SingleSound, №17 SingleSound, №18 SingleSound · mixerGroup → №19 FM |
> | 8 | GroupTrack | — | modules → №20 SingleSound, №21 SingleSound · mixerGroup → №22 Static |
> | 9 | ReturnTrack | — | mixerReturn → №23 Spatializer |
> | 10 | ReturnTrack | — | mixerReturn → №24 Object |
> | 11 | Timeline | isProxyEnabled = false | — |
> | 12 | ParameterProxy | — | modules → №17 SingleSound, №20 SingleSound, №21 SingleSound, №16 SingleSound, №18 SingleSound · preset → Freq / GameParameter |
> | 13 | EventMixerMaster | — | effectChain → №25 MixerBusEffectChain · panner → №26 MixerBusPanner · mixer → №2 EventMixer |
> | 14 | MixerBusEffectChain | — | effects → №27 MixerBusFader |
> | 15 | MixerBusPanner | — | — |
> | 16 | SingleSound | isCutoff = true · start = 1 · length = 0.80000007152557373 · maxVoices = 1 · looping = true | fadeInCurve → №28 FadeCurve · fadeOutCurve → №29 FadeCurve · audioFile → Music/music_radio_station_lofi_loop.ogg |
> | 17 | SingleSound | isCutoff = true · start = 2.2000000000000002 · length = 0.79999999999999982 · maxVoices = 1 · looping = true | fadeInCurve → №30 FadeCurve · audioFile → Music/music_radio_station_hiphop_loop.ogg |
> | 18 | SingleSound | isCutoff = true · length = 0.60000008344650269 · maxVoices = 1 · looping = true | fadeOutCurve → №31 FadeCurve · audioFile → Music/music_radio_station_rock_loop.ogg |
> | 19 | EventMixerGroup | volume = -80 · name = FM | effectChain → №32 MixerBusEffectChain · panner → №33 MixerBusPanner · output → №13 EventMixerMaster |
> | 20 | SingleSound | start = 1.6000000000000001 · length = 0.80000033378601065 · maxVoices = 1 · looping = true | fadeInCurve → №34 FadeCurve · fadeOutCurve → №35 FadeCurve · audioFile → Character/noise_short.ogg |
> | 21 | SingleSound | start = 0.40000000000000002 · length = 0.80000016689300535 · maxVoices = 1 · looping = true | fadeInCurve → №36 FadeCurve · fadeOutCurve → №37 FadeCurve · audioFile → Character/noise_short.ogg |
> | 22 | EventMixerGroup | name = Static | effectChain → №38 MixerBusEffectChain · panner → №39 MixerBusPanner · output → №19 FM |
> | 23 | EventMixerReturn | name = Spatializer | effectChain → №40 MixerBusEffectChain · panner → №41 MixerBusPanner · output → №13 EventMixerMaster |
> | 24 | EventMixerReturn | name = Object | effectChain → №42 MixerBusEffectChain · panner → №43 MixerBusPanner · output → №13 EventMixerMaster |
> | 25 | MixerBusEffectChain | — | effects → №44 MixerBusFader |
> | 26 | MixerBusPanner | — | — |
> | 27 | MixerBusFader | — | — |
> | 28 | FadeCurve | — | startPoint → №45 AutomationPoint · endPoint → №46 AutomationPoint |
> | 29 | FadeCurve | — | startPoint → №47 AutomationPoint · endPoint → №48 AutomationPoint |
> | 30 | FadeCurve | — | startPoint → №49 AutomationPoint · endPoint → №50 AutomationPoint |
> | 31 | FadeCurve | — | startPoint → №51 AutomationPoint · endPoint → №52 AutomationPoint |
> | 32 | MixerBusEffectChain | — | effects → №53 MixerSend, №54 MixerSend, №55 MixerBusFader |
> | 33 | MixerBusPanner | — | — |
> | 34 | FadeCurve | — | startPoint → №56 AutomationPoint · endPoint → №57 AutomationPoint |
> | 35 | FadeCurve | — | startPoint → №58 AutomationPoint · endPoint → №59 AutomationPoint |
> | 36 | FadeCurve | — | startPoint → №60 AutomationPoint · endPoint → №61 AutomationPoint |
> | 37 | FadeCurve | — | startPoint → №62 AutomationPoint · endPoint → №63 AutomationPoint |
> | 38 | MixerBusEffectChain | — | effects → №64 MixerBusFader |
> | 39 | MixerBusPanner | — | — |
> | 40 | MixerBusEffectChain | — | effects → №65 MixerBusFader, №66 ProxyEffect |
> | 41 | MixerBusPanner | overridingOutputFormat = 1 | — |
> | 42 | MixerBusEffectChain | — | effects → №67 MixerBusFader, №68 ObjectSpatialiserEffect |
> | 43 | MixerBusPanner | — | — |
> | 44 | MixerBusFader | — | — |
> | 45 | AutomationPoint | position = 1 · value = 0 · curveShape = -0.2547189 | — |
> | 46 | AutomationPoint | position = 1.2000000000000002 · value = 1 | — |
> | 47 | AutomationPoint | position = 1.6000000000000001 · value = 1 · curveShape = 0.25471893 | — |
> | 48 | AutomationPoint | position = 1.8 · value = 0 | — |
> | 49 | AutomationPoint | position = 2.2000000000000002 · value = 0 · curveShape = -0.2547189 | — |
> | 50 | AutomationPoint | position = 2.4000000000000004 · value = 1 | — |
> | 51 | AutomationPoint | position = 0.40000000000000002 · value = 1 · curveShape = 0.25471893 | — |
> | 52 | AutomationPoint | position = 0.60000000000000009 · value = 0 | — |
> | 53 | MixerSend | level = 0 · inputFormat = 1 | automators → №69 Automator · mixerReturn → №23 Spatializer |
> | 54 | MixerSend | inputFormat = 1 | automators → №70 Automator · mixerReturn → №24 Object |
> | 55 | MixerBusFader | — | — |
> | 56 | AutomationPoint | position = 1.6000000000000001 · value = 0 · curveShape = -0.2547189 | — |
> | 57 | AutomationPoint | position = 1.8 · value = 1 | — |
> | 58 | AutomationPoint | position = 2.2000000000000002 · value = 1 · curveShape = 0.25471893 | — |
> | 59 | AutomationPoint | position = 2.4000000000000004 · value = 0 | — |
> | 60 | AutomationPoint | position = 0.40000000000000002 · value = 0 · curveShape = -0.2547189 | — |
> | 61 | AutomationPoint | position = 0.60000000000000009 · value = 1 | — |
> | 62 | AutomationPoint | position = 1 · value = 1 · curveShape = 0.25471893 | — |
> | 63 | AutomationPoint | position = 1.2000000000000002 · value = 0 | — |
> | 64 | MixerBusFader | — | — |
> | 65 | MixerBusFader | — | — |
> | 66 | ProxyEffect | inputFormat = 1 | preset → FMOD Spatializer |
> | 67 | MixerBusFader | — | — |
> | 68 | ObjectSpatialiserEffect | overrideRange = true | — |
> | 69 | Automator | nameOfPropertyBeingAutomated = level | automationCurves → №71 AutomationCurve |
> | 70 | Automator | nameOfPropertyBeingAutomated = level | automationCurves → №72 AutomationCurve |
> | 71 | AutomationCurve | — | parameter → Spatializer / GameParameter · automationPoints → №73 AutomationPoint, №74 AutomationPoint, №75 AutomationPoint |
> | 72 | AutomationCurve | — | parameter → Spatializer / GameParameter · automationPoints → №76 AutomationPoint, №77 AutomationPoint, №78 AutomationPoint, №79 AutomationPoint |
> | 73 | AutomationPoint | position = 1 · value = -80 | — |
> | 74 | AutomationPoint | position = 0 · value = 3.81469727e-06 | — |
> | 75 | AutomationPoint | position = 0.98999999999999999 · value = 3.81469727e-06 | — |
> | 76 | AutomationPoint | position = 1.8 · value = 0 | — |
> | 77 | AutomationPoint | position = 1 · value = 0 | — |
> | 78 | AutomationPoint | position = 0 · value = -80 | — |
> | 79 | AutomationPoint | position = 0.98999999999999999 · value = -80 | — |
