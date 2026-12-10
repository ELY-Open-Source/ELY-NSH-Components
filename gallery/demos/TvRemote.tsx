import { View } from "nsh";
import { TvRemote } from "ely/home";

/** 1513 TvRemote: a TV remote: power and input, the arrow pad with OK, and back, home, volume and mute keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <TvRemote />
      <TvRemote variant="primary" />
    </View>
  );
}
