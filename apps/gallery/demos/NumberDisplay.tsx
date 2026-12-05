import { View } from "nsh";
import { NumberDisplay } from "ely-nsh";

export default function NumberDisplayDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <NumberDisplay label="Total samples" unit="smp" value={2116800} />
    </View>
  );
}
