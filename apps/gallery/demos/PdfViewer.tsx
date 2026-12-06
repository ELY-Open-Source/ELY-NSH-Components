import { View } from "nsh";
import { PdfViewer } from "ely-nsh";

export default function PdfViewerDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <PdfViewer name="Session sheet" src="https://raw.githubusercontent.com/ELY-Open-Source/ELY-NSH-Components/main/apps/gallery/assets/session-sheet.pdf" />
    </View>
  );
}
