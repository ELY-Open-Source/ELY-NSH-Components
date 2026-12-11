import { View } from "nsh";
import { SafetyAnnouncement } from "ely/gov";
import { sample } from "../samples/gov";

/** 2506 SafetyAnnouncement: a public safety announcement: the current notice as a card with its date and a read-more key, and earlier notices to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <SafetyAnnouncement title={sample.notice_title} body={sample.notice_body} issued="Dec 9" earlier={sample.earlier_notices} dates={sample.notice_dates} />
      <SafetyAnnouncement title={sample.notice_title} body={sample.notice_body} issued="Dec 9" earlier={sample.earlier_notices} dates={sample.notice_dates} variant="ink" />
    </View>
  );
}
