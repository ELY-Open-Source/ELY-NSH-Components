import { View } from "nsh";
import { QuickActionsGrid } from "ely/banking";

/** 0489 QuickActionsGrid: the everyday actions as a grid of glyph keys: transfer, pay, request, top up, cards and statements. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuickActionsGrid />
      <QuickActionsGrid variant="solid" size="large" />
    </View>
  );
}
