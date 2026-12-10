import { View } from "nsh";
import { StockIndicator } from "ely/commerce";

/** 0595 StockIndicator: how much is left as a lit bar out of a full shelf, with a note that turns to low stock under a threshold and sold out at none. */
export function Demo() {
  return (
    <View class="gap-6">
      <StockIndicator count={28} low={5} full={40} />
      <StockIndicator count={3} low={5} full={40} variant="dot" size="large" />
      <StockIndicator count={0} low={5} full={40} />
    </View>
  );
}
