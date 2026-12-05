import { View } from "nsh";
import { FloatingActionButton } from "ely-nsh";

export default function FloatingActionButtons() {
  return (
    <View class="flex-row items-center gap-6">
      <FloatingActionButton glyph="plus" label="New track" />
      <FloatingActionButton glyph="plus" label="New track" size="large" />
    </View>
  );
}
