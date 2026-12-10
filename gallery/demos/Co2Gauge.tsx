import { View } from "nsh";
import { Co2Gauge } from "ely/home";

/** 1566 Co2Gauge: the CO2 in a room on a dial from 400 to 2000 ppm, with a lamp that asks for air past 1000. */
export function Demo() {
  return (
    <View class="gap-6">
      <Co2Gauge room="Office" ppm={1240} />
      <Co2Gauge room="Bedroom" ppm={620} variant="ink" />
    </View>
  );
}
