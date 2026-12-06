import { signal, View } from "nsh";
import { Countdown } from "ely-nsh";

export default function CountdownDemo() {
  const until = Date.now() + ((2 * 24 + 5) * 60 + 30) * 60 * 1000;
  return (
    <View class="w-full max-w-[720px] gap-9">
      <Countdown label="Mix deadline" until={until} />
    </View>
  );
}
