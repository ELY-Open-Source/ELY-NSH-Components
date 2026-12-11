import { View } from "nsh";
import { SocSohGauge } from "ely/energy";

/** 2340 SocSohGauge: charge and health: the state of charge on a dial and the state of health on a bar of lamps. */
export function Demo() {
  return (
    <View class="gap-6">
      <SocSohGauge soc={64} soh={0.93} />
      <SocSohGauge soc={12} soh={0.81} variant="meter" />
    </View>
  );
}
