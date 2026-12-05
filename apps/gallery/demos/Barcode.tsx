import { View } from "nsh";
import { Barcode } from "ely-nsh";

export default function BarcodeDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Barcode label="Reel catalog no." value="REEL-0427-A" />
    </View>
  );
}
