import { View } from "nsh";
import { TemperatureLog } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0771 TemperatureLog: a reefer's temperature over the trip as a trace between its low and high limits, a lamp lit while it is out of range, and each excursion listed. */
export function Demo() {
  return (
    <View class="gap-6">
      <TemperatureLog ticks={sample.reading_times} readings={sample.readings} limits={[2, 8]} excursions={sample.excursions} />
      <TemperatureLog ticks={sample.reading_times} readings={sample.readings} limits={[2, 8]} excursions={[]} variant="area" />
    </View>
  );
}
