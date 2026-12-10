import { View } from "nsh";
import { VirtualCardGenerator } from "ely/banking";

/** 0517 VirtualCardGenerator: a virtual card made to order: single-use, merchant-locked or recurring, a spending cap and expiry; the new number shows once made. */
export function Demo() {
  return (
    <View class="gap-6">
      <VirtualCardGenerator />
      <VirtualCardGenerator variant="list" size="small" />
    </View>
  );
}
