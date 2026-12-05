import { signal, View } from "nsh";
import { Alert } from "ely-nsh";

export default function AlertDemo() {
  const shown = signal(true);
  return (
    <View class="w-full max-w-[480px] gap-9">
      {shown() && (
        <Alert
          title="Clipping detected"
          message="Channel 3 peaked above 0 dB during the bounce."
          variant="accent"
          onDismiss={() => shown.set(false)}
        />
      )}
    </View>
  );
}
