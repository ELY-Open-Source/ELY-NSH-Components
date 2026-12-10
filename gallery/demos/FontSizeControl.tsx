import { View } from "nsh";
import { FontSizeControl } from "ely/media";

/** 1969 FontSizeControl: the reader's text size: a stepped slider from small to huge with smaller and larger keys and a sample line set at the chosen size. */
export function Demo() {
  return (
    <View class="gap-6">
      <FontSizeControl step={1} />
      <FontSizeControl step={3} variant="bar" />
    </View>
  );
}
