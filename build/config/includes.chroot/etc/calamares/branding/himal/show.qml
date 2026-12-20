import QtQuick 2.0;
import calamares.slideshow 1.0;
Presentation {
    id: presentation
    Timer { interval: 10000; running: true; repeat: true; onTriggered: presentation.goToNextSlide() }
    Slide { Text { anchors.centerIn: parent; text: "Welcome to HIMAL OS\nFree • Windows 7 Look • Modern Support"; font.pixelSize: 24; horizontalAlignment: Text.AlignHCenter } }
    Slide { Text { anchors.centerIn: parent; text: "Run modern apps and Windows apps (Wine)\nNo key. No activation. Free."; font.pixelSize: 24; horizontalAlignment: Text.AlignHCenter } }
    Slide { Text { anchors.centerIn: parent; text: "Designed & Developed by Khemraj Bhattarai\nMade in Nepal • For Everyone\nkhemraj73@gmail.com"; font.pixelSize: 22; horizontalAlignment: Text.AlignHCenter } }
}
