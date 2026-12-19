import QtQuick 2.0;
import calamares.slideshow 1.0;

Presentation
{
    id: presentation

    Timer {
        interval: 10000
        running: true
        repeat: true
        onTriggered: presentation.goToNextSlide()
    }

    Slide {
        Text {
            anchors.centerIn: parent
            text: "Welcome to HIMAL OS\nLight as Windows 7. Ready like Windows 11."
            font.pixelSize: 24
            horizontalAlignment: Text.AlignHCenter
        }
    }

    Slide {
        Text {
            anchors.centerIn: parent
            text: "Fast, familiar desktop.\nModern apps and hardware support."
            font.pixelSize: 24
            horizontalAlignment: Text.AlignHCenter
        }
    }
}
