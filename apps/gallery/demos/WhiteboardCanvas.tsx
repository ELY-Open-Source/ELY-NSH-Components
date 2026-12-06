import { View } from "nsh";
import { WhiteboardCanvas } from "ely-nsh";

export default function WhiteboardCanvasDemo() {
  return (
    <View class="w-full max-w-[640px]">
      <WhiteboardCanvas label="Whiteboard" />
    </View>
  );
}
