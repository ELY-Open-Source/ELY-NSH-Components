import { View } from "nsh";
import { IrradianceChart } from "ely/energy";
import { sample } from "../samples/energy";

/** 2321 IrradianceChart: sunlight on the site: the irradiance now on a dial, and global and plane-of-array irradiance through the day. */
export function Demo() {
  return (
    <View class="gap-6">
      <IrradianceChart now={860} hours={sample.hours} global={[120, 380, 610, 720, 690, 450, 160]} plane={[150, 470, 780, 860, 820, 540, 190]} />
      <IrradianceChart now={312} hours={sample.hours} global={[80, 210, 290, 330, 300, 190, 70]} plane={[95, 260, 340, 312, 350, 220, 85]} variant="area" />
    </View>
  );
}
