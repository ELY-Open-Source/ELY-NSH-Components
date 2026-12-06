import { signal, View } from "nsh";
import { Banner } from "ely-nsh";

export default function BannerDemo() {
  const shown = signal(true);
  return (
    <View class="w-full max-w-[480px] gap-9">
      {shown() && <Banner title="Offline. Changes sync when the connection returns." action="Retry" onAction={() => shown.set(false)} onDismiss={() => shown.set(false)} />}
    </View>
  );
}
