import QtQuick
import QtQuick.Controls.Material
import QtQuick.Dialogs
import QtQuick.Layouts
import chat.ratatosk.qt
import QtQuick.Templates as T

// Резервная копия: сохранить архив, восстановить аккаунт из архива,
// добавить контакты из архива. Окна живут здесь, а зовут их экраны.
Item {
    id: flow

    required property Backup backup

    function startExport() {
        exportDialog.open()
    }
    function startRestore() {
        unlockDialog.merging = false
        archivePicker.open()
    }
    function startMerge() {
        unlockDialog.merging = true
        archivePicker.open()
    }

    function sizeText(bytes) {
        if (bytes < 1024)
            return qsTr("%1 Б").arg(bytes)
        if (bytes < 1048576)
            return qsTr("%1 КБ").arg((bytes / 1024).toFixed(1))
        if (bytes < 1073741824)
            return qsTr("%1 МБ").arg((bytes / 1048576).toFixed(1))
        return qsTr("%1 ГБ").arg((bytes / 1073741824).toFixed(1))
    }
    function scopeText(scope) {
        return scope === "graph" ? qsTr("Только связи")
            : scope === "noFiles" ? qsTr("Без вложений") : qsTr("Всё")
    }
    function copy(text) {
        clipboard.text = text
        clipboard.selectAll()
        clipboard.copy()
    }

    TextEdit { id: clipboard; visible: false }

    // --- Сохранить архив --------------------------------------------------------

    Dialog {
        id: exportDialog

        property string scope: "everything"
        readonly property bool phraseOk: noPhrase.checked
            || (phrase.text !== "" && phrase.text === phraseAgain.text)

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 480)
        height: Math.min(parent.height - 32, implicitHeight)
        modal: true
        title: qsTr("Сохранить архив")
        onAboutToShow: {
            scope = "everything"
            phrase.clear()
            phraseAgain.clear()
            noPhrase.checked = false
        }

        Flickable {
            anchors.fill: parent
            implicitHeight: exportForm.implicitHeight
            contentHeight: exportForm.implicitHeight
            clip: true

            ColumnLayout {
                id: exportForm

                width: parent.width
                spacing: 6

                // Секрет устройства в архив не попадает.
                Label {
                    Layout.fillWidth: true
                    visible: Session.deviceBound
                    text: qsTr("Аккаунт привязан к этому компьютеру: восстановить его из архива получится только здесь — секрет устройства в архив не попадает.")
                    wrapMode: Text.Wrap
                    color: Material.color(Material.Orange)
                    font.pixelSize: 12
                }
                Label {
                    text: qsTr("Что сохранить")
                    font.bold: true
                }
                Repeater {
                    model: [
                        { scope: "everything", name: qsTr("Всё"), hint: qsTr("Переписка, вложения, знакомства — перенос целиком") },
                        { scope: "noFiles", name: qsTr("Без вложений"), hint: qsTr("Легче на порядок; файлы остаются на этом устройстве") },
                        { scope: "graph", name: qsTr("Только связи"), hint: qsTr("Контакты, аватарки и своя личность — без истории") }
                    ]

                    delegate: ColumnLayout {
                        required property var modelData

                        Layout.fillWidth: true
                        spacing: 0

                        RadioButton {
                            text: modelData.name
                            checked: exportDialog.scope === modelData.scope
                            onClicked: exportDialog.scope = modelData.scope
                        }
                        Label {
                            Layout.fillWidth: true
                            Layout.leftMargin: 44
                            text: modelData.hint
                            opacity: 0.7
                            font.pixelSize: 12
                            wrapMode: Text.Wrap
                        }
                    }
                }

                Label {
                    Layout.fillWidth: true
                    Layout.topMargin: 8
                    text: qsTr("Ей вы будете открывать архив. Мы её не храним и не покажем.")
                    opacity: 0.7
                    font.pixelSize: 12
                    wrapMode: Text.Wrap
                }
                Field {
                    id: phrase
                    Layout.fillWidth: true
                    enabled: !noPhrase.checked
                    placeholderText: qsTr("Парольная фраза")
                    echoMode: TextInput.Password
                    inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
                }
                Field {
                    id: phraseAgain
                    Layout.fillWidth: true
                    enabled: !noPhrase.checked
                    placeholderText: qsTr("Повторите фразу")
                    echoMode: TextInput.Password
                    inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
                }
                Label {
                    visible: !noPhrase.checked && phraseAgain.text !== "" && phrase.text !== phraseAgain.text
                    text: qsTr("Фразы не совпадают")
                    color: Material.color(Material.Red)
                    font.pixelSize: 12
                }
                CheckBox {
                    id: noPhrase
                    text: qsTr("Без фразы — только ключ")
                }
                Label {
                    Layout.fillWidth: true
                    Layout.leftMargin: 44
                    text: qsTr("Архив откроется только 52-значным ключом, который покажем после сохранения.")
                    opacity: 0.7
                    font.pixelSize: 12
                    wrapMode: Text.Wrap
                }
            }
        }

        footer: DialogButtonBox {
            Button {
                flat: true
                text: qsTr("Отмена")
                DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            }
            Button {
                flat: true
                enabled: exportDialog.phraseOk
                text: qsTr("Выбрать место и сохранить")
                onClicked: savePicker.open()
            }
        }
    }

    FileDialog {
        id: savePicker

        title: qsTr("Сохранить архив")
        fileMode: FileDialog.SaveFile
        defaultSuffix: "ratatosk"
        nameFilters: [qsTr("Архив Ratatosk") + " (*.ratatosk)", qsTr("Все файлы") + " (*)"]
        currentFile: "file:///" + "ratatosk-" + Qt.formatDate(new Date(), "yyyy-MM-dd") + ".ratatosk"
        onAccepted: {
            exportDialog.close()
            flow.backup.saveArchive(selectedFile, exportDialog.scope, noPhrase.checked ? "" : phrase.text)
        }
    }

    // --- Открыть архив: восстановить или добавить контакты ----------------------

    FileDialog {
        id: archivePicker

        title: qsTr("Выберите архив")
        fileMode: FileDialog.OpenFile
        nameFilters: [qsTr("Архив Ratatosk") + " (*.ratatosk)", qsTr("Все файлы") + " (*)"]
        onAccepted: {
            // Чем открывается архив и что в нём — без ключа и фразы.
            const peeked = flow.backup.peek(selectedFile)
            if (peeked.startsWith("!")) {
                problem.text = qsTr("Не удалось прочитать архив: %1").arg(peeked.substring(1))
                return problem.open()
            }
            const parts = peeked.split("\t")
            unlockDialog.archive = selectedFile
            unlockDialog.scope = parts[0]
            unlockDialog.takesPhrase = parts[1] === "1"
            unlockDialog.open()
        }
    }

    Dialog {
        id: unlockDialog

        property bool merging: false
        property string archive: ""
        property string scope: ""
        property bool takesPhrase: true

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 460)
        modal: true
        title: merging ? qsTr("Добавить контакты из архива") : qsTr("Восстановить из архива")
        onAboutToShow: {
            byKey.currentIndex = takesPhrase ? 0 : 1
            secret.clear()
            label.text = qsTr("Восстановленный")
        }
        onOpened: secret.forceActiveFocus()

        ColumnLayout {
            anchors.fill: parent
            spacing: 8

            Label {
                Layout.fillWidth: true
                text: qsTr("В архиве: %1").arg(flow.scopeText(unlockDialog.scope))
                opacity: 0.7
                wrapMode: Text.Wrap
            }
            TabBar {
                id: byKey
                Layout.fillWidth: true
                // Архив без фразы открывается только ключом.
                visible: unlockDialog.takesPhrase

                TabButton { text: qsTr("Фраза") }
                TabButton { text: qsTr("У меня есть ключ") }
            }
            Field {
                id: secret
                Layout.fillWidth: true
                placeholderText: byKey.currentIndex === 1 ? qsTr("Ключ архива") : qsTr("Парольная фраза")
                echoMode: byKey.currentIndex === 1 ? TextInput.Normal : TextInput.Password
                inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
            }
            Field {
                id: label
                Layout.fillWidth: true
                visible: !unlockDialog.merging
                placeholderText: qsTr("Название аккаунта на этом компьютере")
            }
        }

        footer: DialogButtonBox {
            Button {
                flat: true
                text: qsTr("Отмена")
                DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            }
            Button {
                flat: true
                enabled: secret.text !== "" && (unlockDialog.merging || label.text.trim() !== "")
                text: unlockDialog.merging ? qsTr("Добавить") : qsTr("Восстановить")
                onClicked: {
                    unlockDialog.close()
                    if (unlockDialog.merging)
                        flow.backup.merge(unlockDialog.archive, byKey.currentIndex === 1, secret.text)
                    else
                        flow.backup.restore(unlockDialog.archive, byKey.currentIndex === 1, secret.text, label.text)
                    secret.clear()
                }
            }
        }
    }

    Dialog {
        id: problem

        property alias text: problemText.text

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 420)
        modal: true
        standardButtons: Dialog.Close

        ColumnLayout {
            anchors.fill: parent

            Label {
                id: problemText
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
            }
        }
    }

    // --- Ход и итог --------------------------------------------------------------

    Dialog {
        id: outcome

        readonly property string state: flow.backup.state

        parent: T.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(parent.width - 32, 480)
        height: Math.min(parent.height - 32, implicitHeight)
        modal: true
        // Пока идёт работа, окно не закрыть: уйти некуда, а архив пишется.
        closePolicy: state === "working" ? Popup.NoAutoClose : Popup.CloseOnEscape
        visible: state !== "idle"
        title: state === "working" ? qsTr("Резервная копия")
            : state === "exported" ? qsTr("Архив сохранён")
            : state === "imported" ? qsTr("Аккаунт восстановлен")
            : state === "merged" ? qsTr("Контакты добавлены")
            : qsTr("Резервная копия")
        onClosed: flow.backup.clear()

        component Note: Label {
            Layout.fillWidth: true
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
        }

        Flickable {
            anchors.fill: parent
            implicitHeight: report.implicitHeight
            contentHeight: report.implicitHeight
            clip: true

            ColumnLayout {
                id: report

                width: parent.width
                spacing: 10

                RowLayout {
                    Layout.fillWidth: true
                    visible: outcome.state === "working"
                    spacing: 12

                    BusyIndicator { Layout.preferredWidth: 36; Layout.preferredHeight: 36 }
                    Note { text: qsTr("Идёт работа с архивом — это может занять время…") }
                }

                Note {
                    visible: outcome.state === "failed"
                    text: qsTr("Не получилось: %1").arg(flow.backup.message)
                    color: Material.color(Material.Red)
                }

                // Архив сохранён.
                Note {
                    visible: outcome.state === "exported"
                    text: qsTr("Файл: %1").arg(flow.backup.path)
                    wrapMode: Text.WrapAnywhere
                }
                Note {
                    visible: outcome.state === "exported"
                    text: qsTr("Вложений: %1, %2").arg(flow.backup.files).arg(flow.sizeText(flow.backup.bytes))
                    opacity: 0.7
                }
                Label {
                    visible: outcome.state === "exported"
                    text: qsTr("Ключ архива")
                    font.bold: true
                }
                TextArea {
                    Layout.fillWidth: true
                    visible: outcome.state === "exported"
                    text: flow.backup.keyText
                    readOnly: true
                    selectByMouse: true
                    persistentSelection: true
                    wrapMode: TextEdit.WrapAnywhere
                    font.family: "monospace"

                    TextTools { edit: parent }
                }
                Note {
                    visible: outcome.state === "exported"
                    text: flow.backup.lockedByPhrase
                        ? qsTr("Архив открывается вашей фразой. Если забудете её — откроете этой строкой.")
                        : qsTr("Без этой строки архив не откроется никогда. Сохраните её в менеджер паролей.")
                    color: flow.backup.lockedByPhrase ? Material.foreground : Material.color(Material.Orange)
                }

                // Аккаунт восстановлен.
                Note {
                    visible: outcome.state === "imported"
                    text: qsTr("Контактов: %1, сообщений: %2, вложений: %3").arg(flow.backup.contacts).arg(flow.backup.messages).arg(flow.backup.files)
                }
                Note {
                    visible: outcome.state === "imported" && flow.backup.wholeFiles < flow.backup.files
                    text: qsTr("Вложений доехало целиком %1 из %2 — остальные остались на прежнем устройстве и показываются неполученными.").arg(flow.backup.wholeFiles).arg(flow.backup.files)
                }
                // Три вещи, которые ядро велит сказать после ввоза.
                Note {
                    visible: outcome.state === "imported"
                    text: qsTr("Прежним устройством с этим аккаунтом пользоваться больше нельзя: два устройства с одной личностью запутают собеседников. Для второго экрана есть режим компаньона.")
                    color: Material.color(Material.Orange)
                }
                Note {
                    visible: outcome.state === "imported"
                    text: qsTr("Аккаунт открывается прежним PIN — тем, что был на старом устройстве.")
                }
                Note {
                    visible: outcome.state === "imported"
                    text: qsTr("Если на прежнем устройстве аккаунт был привязан к нему (секрет устройства), здесь он не откроется: этот секрет в архив не попадает.")
                    opacity: 0.7
                }

                // Контакты добавлены.
                Note {
                    visible: outcome.state === "merged"
                    text: qsTr("Добавлено: %1. Уже были: %2 (их не трогали).").arg(flow.backup.added).arg(flow.backup.known)
                }
                Note {
                    visible: outcome.state === "merged" && !flow.backup.ownGraph
                    text: qsTr("Список чужой: никто из добавленных не сверен, локальные имена не перенесены.")
                }
                Note {
                    visible: outcome.state === "merged" && flow.backup.refused > 0
                    text: qsTr("Негодных записей: %1 — стоит проверить, откуда этот архив.").arg(flow.backup.refused)
                    color: Material.color(Material.Orange)
                }
            }
        }

        footer: DialogButtons {
            visible: outcome.state !== "working"

            Button {
                flat: true
                // Ключ показан один раз: закрыть — значит подтвердить, что он сохранён.
                text: outcome.state === "exported" ? qsTr("Я сохранил ключ")
                    : outcome.state === "failed" ? qsTr("Закрыть") : qsTr("Готово")
                onClicked: flow.backup.clear()
            }
            Button {
                flat: true
                visible: outcome.state === "exported"
                text: qsTr("Копировать")
                onClicked: flow.copy(flow.backup.keyText)
            }
            Button {
                flat: true
                visible: outcome.state === "exported"
                text: qsTr("Показать в папке")
                onClicked: Qt.openUrlExternally("file://" + flow.backup.path.substring(0, flow.backup.path.lastIndexOf("/")))
            }
        }
    }
}
