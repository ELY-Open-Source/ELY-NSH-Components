import { View } from "nsh";
import { Counter } from "ely-nsh";

export default function CounterDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Counter label="Takes" value={12} />
    </View>
  );
}
