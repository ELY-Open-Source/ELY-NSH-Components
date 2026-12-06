import { View } from "nsh";
import { JsonViewer } from "ely-nsh";

const session = { session: { tempo: 124, key: "Am", rate: 48000, depth: 16 } };

export default function JsonViewerDemo() {
  return (
    <View class="w-full max-w-[480px]">
      <JsonViewer label="Session JSON" source={JSON.stringify(session)} />
    </View>
  );
}
