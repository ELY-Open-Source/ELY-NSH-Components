import { View } from "nsh";
import { IconButton, Toolbar } from "ely-nsh";

export default function ToolbarDemo() {
  return (
    <View class="w-full max-w-[640px]">
      <Toolbar label="Transport">
        <IconButton glyph="play" />
        <IconButton glyph="stop" />
        <IconButton glyph="record" />
      </Toolbar>
    </View>
  );
}
