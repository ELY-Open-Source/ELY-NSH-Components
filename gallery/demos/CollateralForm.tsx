import { View } from "nsh";
import { CollateralForm } from "ely/banking";

/** 0562 CollateralForm: what secures a loan: the kind of asset, what it is, what it is worth and a photo of it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CollateralForm photo="" />
      <CollateralForm photo="" variant="bare" size="small" />
    </View>
  );
}
