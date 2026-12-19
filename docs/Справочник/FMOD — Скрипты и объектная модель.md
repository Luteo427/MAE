# Скрипты и объектная модель

[[09 Указатель руководства]]

## 25. Scripting

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-terminal-reference.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-terminal-reference.html)

- [25.1 Script Files](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-terminal-reference.html#script-files)
- [25.2 Terminal interface](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-terminal-reference.html#terminal-interface)
- [25.3 Scripting examples](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-terminal-reference.html#scripting-examples)
  - [25.3.1 Creating and Deleting an Event](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-terminal-reference.html#creating-and-deleting-an-event)
  - [25.3.2 Checking the Tool Version](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-terminal-reference.html#checking-the-tool-version)
  - [25.3.3 Modifying the Global Context](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-terminal-reference.html#modifying-the-global-context)
  - [25.3.4 Custom Menus](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-terminal-reference.html#custom-menus)
  - [25.3.5 Custom Save & Build Menu Item](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-terminal-reference.html#custom-save-build-menu-item)
  - [25.3.6 Setting Master Volume](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-terminal-reference.html#setting-master-volume)
  - [25.3.7 Selecting an Event and Setting Timeline Position](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-terminal-reference.html#selecting-an-event-and-setting-timeline-position)
  - [25.3.8 Adding a New Audio Track to the Selected Event](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-terminal-reference.html#adding-a-new-audio-track-to-the-selected-event)
  - [25.3.9 Creating a Multi-Instrument and Adding Instruments to its Playlist](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-terminal-reference.html#creating-a-multi-instrument-and-adding-instruments-to-its-playlist)
  - [25.3.10 Sort Audio Files After They're Imported](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-terminal-reference.html#sort-audio-files-after-theyre-imported)

## 26. Scripting API Reference | Globals

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-globals.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-globals.html)

- [Globals](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-globals.html#globals)
  - [console.log(msg)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-globals.html#consolelogmsg)
  - [console.warn(msg)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-globals.html#consolewarnmsg)
  - [console.error(msg)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-globals.html#consoleerrormsg)
  - [console.dump(object)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-globals.html#consoledumpobject)
  - [alert(msg)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-globals.html#alertmsg)
  - [studio.os.platform](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-globals.html#studioosplatform)
  - [studio.application.filePath](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-globals.html#studioapplicationfilepath)
  - [studio.version](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-globals.html#studioversion)
  - [__dirname](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-globals.html#__dirname)
  - [__filename](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-globals.html#__filename)

## 26. Scripting API Reference | Menu

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-menu.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-menu.html)

- [Module: Menu](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-menu.html#module-menu)
  - [menu.addMenuItem(description)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-menu.html#menuaddmenuitemdescription)
  - [menu.removeMenuItem(description)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-menu.html#menuremovemenuitemdescription)
  - [menu.menuItems()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-menu.html#menumenuitems)

## 26. Scripting API Reference | Project.Entity

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-entity.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-entity.html)

- [entity.isAbstract](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-entity.html#entityisabstract)
- [entity.isGlobal](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-entity.html#entityisglobal)
- [entity.isSingleton](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-entity.html#entityissingleton)
- [entity.properties](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-entity.html#entityproperties)
- [entity.superEntities](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-entity.html#entitysuperentities)
- [entity.document](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-entity.html#entitydocument)
- [entity.findInstances](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-entity.html#entityfindinstances)
- [entity.singletonInstance](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-entity.html#entitysingletoninstance)
- [Relationship Description Object](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-entity.html#relationship-description-object)
- [Property Description Object](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-entity.html#property-description-object)
- [entity.relationships](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-entity.html#entityrelationships)

## 26. Scripting API Reference | Project.ManagedObject

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-managedobject.html)

  - [ManagedObject](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedobject)
  - [ManagedPropertyMap](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedpropertymap)
  - [ManagedProperty](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedproperty)
  - [ManagedRelationshipMap](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationshipmap)
  - [ManagedRelationship](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationship)
- [ManagedObject.entity](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedobjectentity)
- [ManagedObject.id](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedobjectid)
- [ManagedObject.isValid](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedobjectisvalid)
- [ManagedObject.properties](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedobjectproperties)
- [ManagedObject.%property_name%](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedobjectproperty_name)
- [ManagedObject.%relationship_name%](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedobjectrelationship_name)
- [ManagedObject.relationships](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedobjectrelationships)
- [ManagedObject.document](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedobjectdocument)
- [ManagedObject.dump](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedobjectdump)
- [ManagedObject.isOfExactType](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedobjectisofexacttype)
- [ManagedObject.isOfType](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedobjectisoftype)
- [ManagedPropertyMap.parent](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedpropertymapparent)
- [ManagedPropertyMap.%property_name%](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedpropertymapproperty_name)
- [ManagedPropertyMap.dump](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedpropertymapdump)
- [ManagedProperty.dataType](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedpropertydatatype)
- [ManagedProperty.defaultValue](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedpropertydefaultvalue)
- [ManagedProperty.name](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedpropertyname)
- [ManagedProperty.parent](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedpropertyparent)
- [ManagedProperty.dump](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedpropertydump)
- [ManagedProperty.setValue](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedpropertysetvalue)
- [ManagedProperty.value](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedpropertyvalue)
- [ManagedRelationshipMap.parent](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationshipmapparent)
- [ManagedRelationshipMap.%relationship_name%](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationshipmaprelationship_name)
- [ManagedRelationshipMap.dump](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationshipmapdump)
- [ManagedRelationship.cardinality](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationshipcardinality)
- [ManagedRelationship.destinations](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationshipdestinations)
- [ManagedRelationship.name](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationshipname)
- [ManagedRelationship.isOrdered](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationshipisordered)
- [ManagedRelationship.parent](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationshipparent)
- [ManagedRelationship.add](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationshipadd)
- [ManagedRelationship.dump](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationshipdump)
- [ManagedRelationship.insert](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationshipinsert)
- [ManagedRelationship.remove](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationshipremove)
- [ManagedRelationship.isOrdered](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-managedobject.html#managedrelationshipisordered_1)

## 26. Scripting API Reference | Project.Model.Asset

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-asset.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model-asset.html)

- [model.Asset](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-asset.html#modelasset)
- [model.AudioFile](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-asset.html#modelaudiofile)
- [Asset.getAbsoluteAssetPath](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-asset.html#assetgetabsoluteassetpath)
- [Asset.getAssetPath](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-asset.html#assetgetassetpath)
- [Asset.setAssetPath](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-asset.html#assetsetassetpath)

## 26. Scripting API Reference | Project.Model.AutomatableObject

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-automatableobject.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model-automatableobject.html)

- [model.AutomatableObject](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-automatableobject.html#modelautomatableobject)
- [AutomatableObject.addAutomator](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-automatableobject.html#automatableobjectaddautomator)
- [AutomatableObject.addModulator](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-automatableobject.html#automatableobjectaddmodulator)

## 26. Scripting API Reference | Project.Model.AutomationCurve

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-automationcurve.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model-automationcurve.html)

- [model.AutomationCurve](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-automationcurve.html#modelautomationcurve)
- [AutomationCurve.addAutomationPoint](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-automationcurve.html#automationcurveaddautomationpoint)

## 26. Scripting API Reference | Project.Model.Automator

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-automator.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model-automator.html)

- [model.Automator](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-automator.html#modelautomator)
- [Automator.addAutomationCurve](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-automator.html#automatoraddautomationcurve)

## 26. Scripting API Reference | Project.Model.Bank

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-bank.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model-bank.html)

- [model.Bank](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-bank.html#modelbank)
- [Bank.getPath](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-bank.html#bankgetpath)

## 26. Scripting API Reference | Project.Model.Event

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model-event.html)

- [model.Event](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#modelevent)
- [model.Snapshot](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#modelsnapshot)
- [Event.addGameParameter](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventaddgameparameter)
- [Event.addGroupTrack](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventaddgrouptrack)
- [Event.addMarkerTrack()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventaddmarkertrack)
- [Event.addReturnTrack](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventaddreturntrack)
- [Event.get3DAttributes](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventget3dattributes)
- [Event.getCursorPosition](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventgetcursorposition)
- [Event.getParameterPresets](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventgetparameterpresets)
- [Event.getPath](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventgetpath)
- [Event.getPlayheadPosition](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventgetplayheadposition)
- [Event.is3D](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventis3d)
- [Event.isOneShot](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventisoneshot)
- [Event.isPaused](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventispaused)
- [Event.isPlaying](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventisplaying)
- [Event.isRecording](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventisrecording)
- [Event.isStopping](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventisstopping)
- [Event.keyOff](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventkeyoff)
- [Event.returnToStart](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventreturntostart)
- [Event.set3DAttributes](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventset3dattributes)
- [Event.setCursorPosition](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventsetcursorposition)
- [Event.stopImmediate](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventstopimmediate)
- [Event.stopNonImmediate()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventstopnonimmediate)
- [Event.togglePause](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventtogglepause)
- [Event.toggleRecording](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventtogglerecording)
- [Event.play](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-event.html#eventplay)

## 26. Scripting API Reference | Project.Model.Folder

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-folder.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model-folder.html)

- [model.Folder](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-folder.html#modelfolder)
- [model.MasterAssetFolder](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-folder.html#modelmasterassetfolder)
- [Folder.getItem](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-folder.html#foldergetitem)
- [MasterAssetFolder.getAsset](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-folder.html#masterassetfoldergetasset)

## 26. Scripting API Reference | Project.Model.MixerEffect

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model-mixereffect.html)

- [model.ChannelMixEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelchannelmixeffect)
- [model.ChorusEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelchoruseffect)
- [model.CompressorEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelcompressoreffect)
- [model.ConvolutionReverbEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelconvolutionreverbeffect)
- [model.DelayEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modeldelayeffect)
- [model.FlangerEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelflangereffect)
- [model.GainEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelgaineffect)
- [model.HighpassEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelhighpasseffect)
- [model.HighpassSimpleEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelhighpasssimpleeffect)
- [model.ITEchoEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelitechoeffect)
- [model.LimiterEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modellimitereffect)
- [model.LoudnessMeter](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelloudnessmeter)
- [model.LowpassEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modellowpasseffect)
- [model.LowpassSimpleEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modellowpasssimpleeffect)
- [model.MixerBusEffectChain](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelmixerbuseffectchain)
- [model.MixerBusFader](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelmixerbusfader)
- [model.MixerBusPanner](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelmixerbuspanner)
- [model.MixerEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelmixereffect)
- [model.MixerSend](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelmixersend)
- [model.MultibandEqEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelmultibandeqeffect)
- [model.ObjectSpatialiserEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelobjectspatialisereffect)
- [model.PannerEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelpannereffect)
- [model.ParamEqEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelparameqeffect)
- [model.PitchShifterEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelpitchshiftereffect)
- [model.SFXReverbEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelsfxreverbeffect)
- [model.Sidechain](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelsidechain)
- [model.SpatialEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelspatialeffect)
- [model.SpatialiserEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelspatialisereffect)
- [model.ThreeEQEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modelthreeeqeffect)
- [model.TransceiverEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modeltransceivereffect)
- [model.TremoloEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modeltremoloeffect)
- [MixerBusEffectChain.addEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#mixerbuseffectchainaddeffect)
- [ConvolutionReverbEffect.setIRFromFilePath](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#convolutionreverbeffectsetirfromfilepath)
- [model.DistortionEffect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixereffect.html#modeldistortioneffect)

## 26. Scripting API Reference | Project.Model.MixerStrip

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model-mixerstrip.html)

- [model.EventMixerGroup](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html#modeleventmixergroup)
- [model.EventMixerMaster](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html#modeleventmixermaster)
- [model.EventMixerReturn](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html#modeleventmixerreturn)
- [model.MixerBus](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html#modelmixerbus)
- [model.MixerGroup](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html#modelmixergroup)
- [model.MixerInput](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html#modelmixerinput)
- [model.MixerMaster](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html#modelmixermaster)
- [model.MixerPort](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html#modelmixerport)
- [model.MixerReturn](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html#modelmixerreturn)
- [model.MixerStrip](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html#modelmixerstrip)
- [model.MixerVCA](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html#modelmixervca)
- [MixerBus.getInputFormat](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html#mixerbusgetinputformat)
- [MixerBus.getOutputFormat](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html#mixerbusgetoutputformat)
- [MixerStrip.getPath](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-mixerstrip.html#mixerstripgetpath)

## 26. Scripting API Reference | Project.Model.Modulator

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-modulator.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model-modulator.html)

- [model.ADSRModulator](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-modulator.html#modeladsrmodulator)
- [model.AutopitchModulator](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-modulator.html#modelautopitchmodulator)
- [model.LFOModulator](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-modulator.html#modellfomodulator)
- [model.Modulator](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-modulator.html#modelmodulator)
- [model.RandomizerModulator](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-modulator.html#modelrandomizermodulator)
- [model.SidechainModulator](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-modulator.html#modelsidechainmodulator)

## 26. Scripting API Reference | Project.Model.Parameter

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model-parameter.html)

- [model.ActionSheet](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html#modelactionsheet)
- [model.GameParameter](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html#modelgameparameter)
- [model.Parameter](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html#modelparameter)
- [model.ParameterPreset](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html#modelparameterpreset)
- [model.ParameterProxy](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html#modelparameterproxy)
- [model.Timeline](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html#modeltimeline)
- [GameParameter.getCursorPosition](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html#gameparametergetcursorposition)
- [GameParameter.setCursorPosition](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html#gameparametersetcursorposition)
- [Parameter.getPlayheadPosition](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html#parametergetplayheadposition)
- [ParameterPreset.getPath](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html#parameterpresetgetpath)
- [ParameterProxy.getCursorPosition](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html#parameterproxygetcursorposition)
- [ParameterProxy.setCursorPosition](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html#parameterproxysetcursorposition)
- [Timeline.getCursorPosition()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html#timelinegetcursorposition)
- [Timeline.setCursorPosition](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-parameter.html#timelinesetcursorposition)

## 26. Scripting API Reference | Project.Model.Sound

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-sound.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model-sound.html)

- [model.CommandSound](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-sound.html#modelcommandsound)
- [model.EventSound](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-sound.html#modeleventsound)
- [model.MultiSound](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-sound.html#modelmultisound)
- [model.PluginSound](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-sound.html#modelpluginsound)
- [model.ProgrammerSound](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-sound.html#modelprogrammersound)
- [model.SilenceSound](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-sound.html#modelsilencesound)
- [model.SingleSound](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-sound.html#modelsinglesound)
- [model.Sound](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-sound.html#modelsound)
- [model.SoundScatterer](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-sound.html#modelsoundscatterer)
- [Sound.setFadeInCurve](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-sound.html#soundsetfadeincurve)
- [Sound.setFadeOutCurve](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-sound.html#soundsetfadeoutcurve)

## 26. Scripting API Reference | Project.Model.Track

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-track.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model-track.html)

- [model.AudioTrack](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-track.html#modelaudiotrack)
- [model.GroupTrack](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-track.html#modelgrouptrack)
- [model.MarkerTrack](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-track.html#modelmarkertrack)
- [AudioTrack.addAutomationTrack](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-track.html#audiotrackaddautomationtrack)
- [GroupTrack.addSound](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-track.html#grouptrackaddsound)
- [GroupBus.getItem](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-track.html#groupbusgetitem)
- [MarkerTrack.addNamedMarker](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-track.html#markertrackaddnamedmarker)
- [MarkerTrack.addRegion](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-track.html#markertrackaddregion)
- [MarkerTrack.addSustainPoint](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-track.html#markertrackaddsustainpoint)
- [MarkerTrack.addTransitionMarker](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-track.html#markertrackaddtransitionmarker)
- [MarkerTrack.addTransitionRegion](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-track.html#markertrackaddtransitionregion)

## 26. Scripting API Reference | Project.Model.Triggerable

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-triggerable.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model-triggerable.html)

- [model.Triggerable](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-triggerable.html#modeltriggerable)
- [Triggerable.addParameterCondition](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model-triggerable.html#triggerableaddparametercondition)

## 26. Scripting API Reference | Project.Model

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-model.html)

- [model.document](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model.html#modeldocument)
- [model.%entity_name%](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-model.html#modelentity_name)

## 26. Scripting API Reference | Project.Workspace

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-workspace.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project-workspace.html)

- [workspace.addEvent](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-workspace.html#workspaceaddevent)
- [workspace.addGameParameter](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-workspace.html#workspaceaddgameparameter)
- [workspace.addTag](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-workspace.html#workspaceaddtag)
- [workspace.createPlugin](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project-workspace.html#workspacecreateplugin)

## 26. Scripting API Reference | Project

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-project.html)

- [project.build](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectbuild)
- [project.create](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectcreate)
- [project.deleteObject](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectdeleteobject)
- [project.exportGUIDs](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectexportguids)
- [project.findAvailablePlugins](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectfindavailableplugins)
- [project.importAudioFile](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectimportaudiofile)
- [project.lookup](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectlookup)
- [project.save](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectsave)
- [project.audioFileImportedConnect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectaudiofileimportedconnect)
- [project.audioFileImportedDisconnect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectaudiofileimporteddisconnect)
- [project.buildEndedConnect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectbuildendedconnect)
- [project.buildEndedDisconnect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectbuildendeddisconnect)
- [project.buildStartedConnect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectbuildstartedconnect)
- [project.buildStartedDisconnect](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectbuildstarteddisconnect)
- [project.filePath](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectfilepath)
- [project.distanceRolloffType](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectdistancerollofftype)
- [project.parameterType](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectparametertype)
- [project.regionLoopMode](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#projectregionloopmode)
- [parameterDefinition](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-project.html#parameterdefinition)

## 26. Scripting API Reference | System

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-system.html)

- [Module: System](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#module-system)
  - [system.require(fileName)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemrequirefilename)
  - [system.backtrace()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systembacktrace)
  - [system.verbose(msg)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemverbosemsg)
  - [system.print(msg)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemprintmsg)
  - [system.warn(msg)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemwarnmsg)
  - [system.error(msg)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemerrormsg)
  - [system.message(msg)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemmessagemsg)
  - [system.question(msg)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemquestionmsg)
  - [system.getText(msg\[, defaultText\])](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemgettextmsg-defaulttext)
  - [system.getNumber(msg\[, defaultText\])](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemgetnumbermsg-defaulttext)
  - [system.start(pathToExecutable, processOptions)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemstartpathtoexecutable-processoptions)
  - [system.startAsync(pathToExecutable, processOptions)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemstartasyncpathtoexecutable-processoptions)
  - [system.readDir(filePath, readDirFiltersFlag)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemreaddirfilepath-readdirfiltersflag)
  - [system.readDirFilters](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemreaddirfilters)
  - [system.getFile(filePath)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemgetfilefilepath)
  - [system.openMode](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systemopenmode)
  - [system.permission](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#systempermission)
- [Class: File](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#class-file)
  - [File.exists()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#fileexists)
  - [File.open(openModeFlag)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#fileopenopenmodeflag)
  - [File.writeText(text)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#filewritetexttext)
  - [File.readText(maxSize)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#filereadtextmaxsize)
  - [File.writeBinary(byteArray)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#filewritebinarybytearray)
  - [File.readBinary(maxSize)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#filereadbinarymaxsize)
  - [File.close()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#fileclose)
  - [File.copy(filePath)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#filecopyfilepath)
  - [File.remove()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#fileremove)
  - [File.size()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#filesize)
  - [File.permissions()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#filepermissions)
  - [File.setPermissions(permissions)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#filesetpermissionspermissions)
- [Class: ScriptProcess](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#class-scriptprocess)
  - [ScriptProcess.isRunning()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#scriptprocessisrunning)
  - [ScriptProcess.readAllStandardOutput()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#scriptprocessreadallstandardoutput)
  - [ScriptProcess.readAllStandardError()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#scriptprocessreadallstandarderror)
  - [ScriptProcess.writeStandardInput(text, timeout)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#scriptprocesswritestandardinputtext-timeout)
  - [ScriptProcess.kill()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-system.html#scriptprocesskill)

## 26. Scripting API Reference | UI

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-ui.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-ui.html)

- [Module: UI](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-ui.html#module-ui)
  - [ui.showModalDialog(description)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-ui.html#uishowmodaldialogdescription)
  - [ui.showModelessDialog(description)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-ui.html#uishowmodelessdialogdescription)
  - [ui.widgetType](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-ui.html#uiwidgettype)
  - [ui.layoutType](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-ui.html#uilayouttype)
  - [ui.alignment](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-ui.html#uialignment)
  - [ui.sizePolicy](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-ui.html#uisizepolicy)
  - [ui.orientation](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-ui.html#uiorientation)
  - [ui.echoMode](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-ui.html#uiechomode)
  - [ui.pathType](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-ui.html#uipathtype)

## 26. Scripting API Reference | Window

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-window.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference-window.html)

- [Module: Window](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-window.html#module-window)
  - [window.open(windowType)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-window.html#windowopenwindowtype)
  - [window.navigateTo(managedObject)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-window.html#windownavigatetomanagedobject)
  - [window.browserCurrent(\[tabName\])](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-window.html#windowbrowsercurrenttabname)
  - [window.browserSelection(\[tabName\])](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-window.html#windowbrowserselectiontabname)
  - [window.editorCurrent()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-window.html#windoweditorcurrent)
  - [window.editorSelection()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-window.html#windoweditorselection)
  - [window.deckCurrent()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-window.html#windowdeckcurrent)
  - [window.deckSelection()](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-window.html#windowdeckselection)
  - [window.actions](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-window.html#windowactions)
  - [window.triggerAction(actionType)](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference-window.html#windowtriggeractionactiontype)

## 26. Scripting API Reference

[На компьютере](file:///C:/Program%20Files/FMOD%20SoundSystem/FMOD%20Studio%202.03.12/documentation/FMOD%20Studio%20User%20Manual/scripting-api-reference.html) · [Онлайн](https://www.fmod.com/docs/2.03/studio/scripting-api-reference.html)
