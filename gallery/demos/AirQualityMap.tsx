import { View } from "nsh";
import { AirQualityMap } from "ely/gov";
import { sample } from "../samples/gov";

/** 2443 AirQualityMap: air quality across the city: the pollutant to show, the stations plotted by reading, and each station's reading in bars. */
export function Demo() {
  return (
    <View class="gap-6">
      <AirQualityMap stations={sample.stations} points={sample.station_points} readings={[38, 62, 115, 44, 71]} pollutant={0} />
      <AirQualityMap stations={sample.stations} points={sample.station_points} readings={[38, 62, 115, 44, 71]} pollutant={0} variant="bubble" />
    </View>
  );
}
