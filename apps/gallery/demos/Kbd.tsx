import { View } from "nsh";
import { Kbd } from "ely-nsh";

export default function KbdDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Kbd text="Cmd + Shift + E" />
    </View>
  );
}
