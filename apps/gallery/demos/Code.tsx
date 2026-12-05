import { View } from "nsh";
import { Code } from "ely-nsh";

export default function CodeDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Code text="bounce --stems" />
    </View>
  );
}
