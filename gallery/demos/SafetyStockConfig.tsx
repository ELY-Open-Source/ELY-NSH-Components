import { View } from "nsh";
import { SafetyStockConfig } from "ely/logistics";

/** 0752 SafetyStockConfig: setting safety stock: the service level on a slider, lead time and demand spread in fields, the safety stock and reorder point worked out as they move, saved with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <SafetyStockConfig level={95} lead={9} daily={10} spread={4} />
      <SafetyStockConfig level={99} lead={14} daily={22} spread={6} variant="steps" />
    </View>
  );
}
