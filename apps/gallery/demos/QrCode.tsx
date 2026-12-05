import { View } from "nsh";
import { QrCode } from "ely-nsh";

export default function QrCodeDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <QrCode label="Shared session" value="https://example.com/session/night-drive" />
    </View>
  );
}
