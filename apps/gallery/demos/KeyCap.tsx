import { View } from "nsh";
import { KeyCap } from "ely-nsh";

export default function KeyCaps() {
  return (
    <View class="flex-row flex-wrap items-center justify-center gap-2">
      <KeyCap label="Esc" size="small" />
      <KeyCap label="Shift" />
      <KeyCap label="Space" size="large" />
      <KeyCap label="Enter" />
    </View>
  );
}
