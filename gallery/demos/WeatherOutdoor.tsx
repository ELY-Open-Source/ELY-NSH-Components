import { View } from "nsh";
import { WeatherOutdoor } from "ely/home";
import { sample } from "../samples/home";

/** 1571 WeatherOutdoor: the weather outside: the temperature on a segment display, the sky, and the humidity, wind and rain. */
export function Demo() {
  return (
    <View class="gap-6">
      <WeatherOutdoor temperature="8.5" sky="Light rain" details={sample.weather_details} />
      <WeatherOutdoor temperature="24.0" sky="Clear" details={sample.weather_details} variant="lcd" />
    </View>
  );
}
