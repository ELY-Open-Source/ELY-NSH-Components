import { View } from "nsh";
import { ProgressRing } from "ely-nsh";

export default function ProgressRingDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <ProgressRing label="Rendering" value={38} />
    </View>
  );
}
