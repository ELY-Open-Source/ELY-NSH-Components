import { View } from "nsh";
import { FilePreview } from "ely-nsh";

export default function FilePreviewDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <FilePreview name="notes.txt" text={"Verse one is sparse\nBring the pad in at bar 9"} />
    </View>
  );
}
