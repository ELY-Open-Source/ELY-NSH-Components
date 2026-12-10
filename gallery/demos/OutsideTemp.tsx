import { View } from "nsh";
import { OutsideTemp } from "ely/car";

/** 1627 OutsideTemp: the air outside the car, with an ice lamp that lights near freezing. */
export function Demo() {
  return (
    <View class="gap-6">
      <OutsideTemp celsius={2.5} />
      <OutsideTemp celsius={21} variant="frame" />
    </View>
  );
}
