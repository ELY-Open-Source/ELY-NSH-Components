import { View } from "nsh";
import { WeatherForecastTrip } from "ely/travel";
import { sample } from "../samples/travel";

/** 1832 WeatherForecastTrip: the weather where the trip goes: the temperature now on a segment readout with a line on it, and the days ahead as highs and lows. */
export function Demo() {
  return (
    <View class="gap-6">
      <WeatherForecastTrip now={sample.weather_now} summary={sample.weather_summary} days={sample.weather_days} highs={sample.weather_highs} lows={sample.weather_lows} />
      <WeatherForecastTrip now={sample.weather_now} summary={sample.weather_summary} days={sample.weather_days} highs={sample.weather_highs} lows={sample.weather_lows} variant="lcd" />
    </View>
  );
}
