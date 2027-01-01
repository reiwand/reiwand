# Known QML pitfalls

## A declared list of components (`list<Component>`)

With Qt 6.12.0 (and perhaps other versions), filling a property declared as `list<Component>` with
several `Component { … }` written in the same file leaves a dangling pointer in the memory of the
script engine:

```qml
readonly property list<Component> pages: [
    Component { LibraryPage {} },
    Component { PlaylistsPage {} }
]
```

When each element is appended, `QQmlVMEMetaObject::list_append` stores a direct pointer to the
list's array and then creates the component's wrapper, which asks for memory. If at that moment a
garbage collection step runs, the array is freed while the list still points to it. What later
occupies that place is overwritten, and the process dies later somewhere else, for example when the
collector destroys the drawing context of a `Canvas` (`Heap::QQuickJSContext2D::destroy`).

It is rare with normal collection (once every several hundred starts), but it always shows with
`QV4_MM_AGGRESSIVE_GC=1`: it dies on load, inside `list_append`, with no code of our own. With
`list<QtObject>` or `list<Kirigami.Action>` it does not happen.

Safe form: declare each component with its `id` and gather the `id`s in a common array.

```qml
readonly property var pages: [libraryPage, playlistsPage]

Component {
    id: libraryPage

    LibraryPage {
    }
}
```

`Main.qml` uses this form. The test `no_page_fills_a_declared_list_of_components`
(`apps/reiwand-app/src/tests/styled.rs`) fails if any file in `apps/reiwand-app/qml` declares
`list<Component>` again.

To check it by hand: `QV4_MM_AGGRESSIVE_GC=1 QT_QPA_PLATFORM=offscreen reiwand-app --check` must
get through the load without dying (it is very slow: it serves to see the startup and the first
units).

## The model of a menu that goes away (`ObjectModel`)

From Qt 6.9 to 6.11.3, and in 6.12.0, the collector of the script engine does not mark the class of the
JavaScript wrapper of an `ObjectModel` whose object is already deleted (QTBUG-149512, corrected in
Qt 6.12.1). If the wrapper is still in use at that moment, its class is freed before it, and the
next collection reads a class that no longer exists: the process dies in `Chunk::sweep`, called
from `GCStateMachine::transition`, with no code of our own in the stack. Every `Menu`, `TabBar` and
`DialogButtonBox` has an `ObjectModel` (`contentModel`), so it can happen when one of them goes
away while the collector works. It is rare. The Flatpak runtime 6.11 has the defect; the AppImage,
with Qt 6.12.1, does not.

All those wrappers share one class. Safe form: one `ObjectModel` that lives as long as the app
keeps the class marked. `App.modelAnchor` (`qml/facade/App.qml`) is that one. The test
`the_app_keeps_an_object_model_alive_for_the_script_memory_sweep` fails without it. Making the
collector work in one go (`QV4_GC_TIMELIMIT=0`) does not avoid the defect. The anchor can go when
the Flatpak runtime brings a Qt with the correction and older versions are no longer supported.
