import { View } from "nsh";
import { PriceAlertTravel } from "ely/travel";
import { sample } from "../samples/travel";

/** 1804 PriceAlertTravel: watching a fare: the route's price now with its trend, a slider for the price to wait for, and a switch to be told when it drops. */
export function Demo() {
  return (
    <View class="gap-6">
      <PriceAlertTravel route={sample.alert_route} price={sample.alert_price} trend={sample.alert_trend} target={120} checked />
      <PriceAlertTravel route={sample.alert_route} price={sample.alert_price} trend={sample.alert_trend} target={90} variant="ink" />
    </View>
  );
}
