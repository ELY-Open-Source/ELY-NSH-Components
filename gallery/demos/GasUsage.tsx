import { View } from "nsh";
import { GasUsage } from "ely/home";
import { sample } from "../samples/home";

/** 1570 GasUsage: the gas meter: its reading in digit cells, and the gas used each day this month as a trace. */
export function Demo() {
  return (
    <View class="gap-6">
      <GasUsage reading={4182} days={sample.gas_days} />
      <GasUsage reading={90217} days={sample.gas_days} variant="ink" />
    </View>
  );
}
