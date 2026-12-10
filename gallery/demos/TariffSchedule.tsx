import { View } from "nsh";
import { TariffSchedule } from "ely/home";
import { sample } from "../samples/home";

/** 1564 TariffSchedule: the electricity price through the day as bars, with each rate band and its price listed below. */
export function Demo() {
  return (
    <View class="gap-6">
      <TariffSchedule hours={sample.tariff_hours} prices={sample.tariff_prices} rates={sample.tariff_rates} />
      <TariffSchedule hours={sample.tariff_hours} prices={sample.tariff_prices} rates={sample.tariff_rates} variant="cells" />
    </View>
  );
}
