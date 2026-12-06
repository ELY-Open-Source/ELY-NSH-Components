import { signal, View } from "nsh";
import { Notification } from "ely-nsh";

export default function NotificationDemo() {
  const shown = signal(true);
  const item = { title: "Bounce finished", body: "Night drive was bounced to stereo", time: "2m" };
  return (
    <View class="w-full max-w-[480px] gap-9">
      {shown() && <Notification title={item.title} message={item.body} time={item.time} onDismiss={() => shown.set(false)} />}
    </View>
  );
}
