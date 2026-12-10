import { View } from "nsh";
import { StockTransferForm } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0748 StockTransferForm: moving stock between warehouses: from and to picked on menus, the SKU, the quantity and the ship date; the same warehouse twice is refused before it goes. */
export function Demo() {
  return (
    <View class="gap-6">
      <StockTransferForm warehouses={sample.warehouses} />
      <StockTransferForm warehouses={sample.warehouses} variant="bare" />
    </View>
  );
}
