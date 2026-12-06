import { host, mount, signal, Text, View } from "nsh";
import { Barcode, QrCode } from "ely-nsh";

// Test-only probes: a Barcode's laid-out size inside a flex-start wrapper, as `code=<w>x<h>`; the launch parameter `only` picks the case.
const only = host.params.only ?? null;
const long = "A".repeat(64);

function Fixture() {
  const code = signal("none");
  const measure = ({ bounds }: { bounds: { size: { width: number; height: number } } }) =>
    code.set(`${Math.round(bounds.size.width)}x${Math.round(bounds.size.height)}`);
  return (
    <View>
      {only === "BarcodeFit" && <View style={{ width: 320 }} onLayout={measure}><Barcode label="Probe code" value="REEL-0427-A" /></View>}
      {only === "BarcodeIntrinsic" && <View style={{ alignSelf: "flex-start" }} onLayout={measure}><Barcode label="Probe code" value="REEL-0427-A" /></View>}
      {only === "BarcodeLong" && <View style={{ width: 320 }}><Barcode label="Probe code" value={long} /></View>}
      {only === "QrLong" && <View style={{ width: 40 }}><QrCode label="Probe code" value={`https://example.com/${long}`} /></View>}
      <Text>{`code=${code()}`}</Text>
    </View>
  );
}

mount(Fixture);
