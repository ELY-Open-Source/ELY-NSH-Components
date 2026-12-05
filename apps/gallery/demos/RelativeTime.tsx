import { View } from "nsh";
import { Label, RelativeTime } from "ely-nsh";

const saved = Date.now() - 4 * 60 * 1000;

export default function RelativeTimeDemo() {
  return (
    <View class="w-full max-w-[480px] gap-3">
      <Label text="Last saved" />
      <RelativeTime time={saved} />
    </View>
  );
}
