import { View } from "nsh";
import { PushNotificationComposer } from "ely/media";
import { sample } from "../samples/media";

/** 2060 PushNotificationComposer: writing a push alert: the title and text within their limits, who gets it, when it goes, a preview as it lands on a phone, and a send key. */
export function Demo() {
  return (
    <View class="gap-6">
      <PushNotificationComposer app={sample.app_name} audiences={sample.audiences} reach={[1820400, 240100, 61200]} />
      <PushNotificationComposer app={sample.app_name} audiences={sample.audiences} reach={[1820400, 240100, 61200]} variant="row" />
    </View>
  );
}
