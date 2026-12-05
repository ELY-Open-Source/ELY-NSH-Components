import { View } from "nsh";
import { Spinner } from "ely-nsh";

export default function SpinnerDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Spinner label="Bouncing" />
    </View>
  );
}
