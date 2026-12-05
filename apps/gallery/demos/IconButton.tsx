import { signal, View } from "nsh";
import { IconButton } from "ely-nsh";

export default function IconButtons() {
  const playing = signal(false);
  return (
    <View class="items-center gap-9">
      <View class="flex-row items-center gap-2">
        <IconButton glyph="plus" label="Add" />
        <IconButton glyph="minus" label="Remove" />
        <IconButton glyph="more" label="More" />
      </View>
      <View class="flex-row items-center gap-2">
        <IconButton glyph={playing() ? "stop" : "play"} label={playing() ? "Stop" : "Play"} variant="outline" size="large" onPress={() => playing.set(!playing())} />
        <IconButton glyph="record" label="Record" variant="outline" size="large" />
      </View>
    </View>
  );
}
