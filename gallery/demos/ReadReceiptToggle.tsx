import { View } from "nsh";
import { ReadReceiptToggle } from "ely/social";

/** 1953 ReadReceiptToggle: whether others see that you have read their messages: a switch over a sample of two messages showing the ticks it gives, and what you give up. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReadReceiptToggle checked={true} />
      <ReadReceiptToggle checked={false} variant="dot" />
    </View>
  );
}
