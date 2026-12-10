import { View } from "nsh";
import { StockExpiryList } from "ely/medical";
import { sample } from "../samples/medical";

/** 0906 StockExpiryList: pharmacy stock running out of date: how many packs expire in each coming month as bars, the lots inside the window picked, and each lot with medicine, lot, date and quantity. */
export function Demo() {
  return (
    <View class="gap-6">
      <StockExpiryList months={sample.months_ahead} counts={sample.expiring_packs} rows={sample.expiry_rows} />
      <StockExpiryList months={sample.months_ahead} counts={sample.expiring_packs} rows={sample.expiry_rows} variant="striped" />
    </View>
  );
}
