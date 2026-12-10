import { View } from "nsh";
import { AirQualityCard } from "ely/home";
import { sample } from "../samples/home";

/** 1565 AirQualityCard: the air indoors on a card: the index above its band, and the particle, VOC and CO2 readings. */
export function Demo() {
  return (
    <View class="gap-6">
      <AirQualityCard index="AQI 32" band="Good" values={sample.air_values} />
      <AirQualityCard index="AQI 118" band="Poor" values={sample.air_values} variant="ink" />
    </View>
  );
}
