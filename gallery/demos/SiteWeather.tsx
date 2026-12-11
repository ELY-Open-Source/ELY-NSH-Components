import { View } from "nsh";
import { SiteWeather } from "ely/energy";
import { sample } from "../samples/energy";

/** 2335 SiteWeather: weather at the site: temperature, wind, gusts, humidity and irradiance now, a lamp while wind passes the cut-out speed, and wind through the day. */
export function Demo() {
  return (
    <View class="gap-6">
      <SiteWeather now={sample.weather_now} gust={14.2} hours={sample.hours} wind={[6.1, 7.4, 9.8, 11.2, 12.6, 10.4, 8.0]} />
      <SiteWeather now={sample.weather_now} gust={27.3} hours={sample.hours} wind={[14.0, 17.2, 21.5, 24.8, 22.1, 19.6, 15.3]} variant="cells" />
    </View>
  );
}
