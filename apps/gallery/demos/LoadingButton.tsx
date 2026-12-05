import { signal, View } from "nsh";
import { LoadingButton } from "ely-nsh";
export default function LoadingButtons() {
  const syncing = signal(false);
  return (
    <View class="flex-row flex-wrap items-center justify-center gap-4">
      <LoadingButton
        label="Sync"
        busy={syncing()}
        onPress={() => {
          syncing.set(true);
          setTimeout(() => syncing.set(false), 1600);
        }}
      />
      <LoadingButton label="Upload" busy />
    </View>
  );
}
