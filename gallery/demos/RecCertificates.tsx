import { View } from "nsh";
import { RecCertificates } from "ely/energy";
import { sample } from "../samples/energy";

/** 2364 RecCertificates: renewable energy certificates: the certificates held, each batch to pick with its source and vintage, and a key to retire those picked. */
export function Demo() {
  return (
    <View class="gap-6">
      <RecCertificates held={18400} batches={sample.rec_batches} sources={sample.rec_sources} />
      <RecCertificates held={2150} batches={sample.rec_batches} sources={sample.rec_sources} variant="list" />
    </View>
  );
}
