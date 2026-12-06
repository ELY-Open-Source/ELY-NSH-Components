import { View } from "nsh";
import { InlineConfirm } from "ely-nsh";

export default function InlineConfirmDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <InlineConfirm label="Delete take" />
    </View>
  );
}
