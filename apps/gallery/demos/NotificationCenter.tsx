import { signal, View } from "nsh";
import { NotificationCenter } from "ely-nsh";

export default function NotificationCenterDemo() {
  const items = signal([
    { title: "Bounce finished", body: "Night drive was bounced to stereo", time: "2m" },
    { title: "Take 4 recorded", body: "Kick take 4 is ready to review", time: "14m" },
    { title: "Stems exported", body: "18 stems saved to the project folder", time: "1h" },
    { title: "Mara joined", body: "Mara Linden joined the session", time: "3h" },
  ]);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <NotificationCenter items={items()}
        onDismiss={({ value }) => items.set(items().filter((_, i) => i !== value))}
        onClear={() => items.set([])} />
    </View>
  );
}
