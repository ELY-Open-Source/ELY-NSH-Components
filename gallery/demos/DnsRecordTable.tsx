import { View } from "nsh";
import { DnsRecordTable } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1243 DnsRecordTable: a zone's DNS records: the zone's name, the records as cells to edit in place, and a row to add a record by type, name and value. */
export function Demo() {
  return (
    <View class="gap-6">
      <DnsRecordTable zone={sample.dns_zone} names={sample.dns_names} kinds={sample.dns_kinds} values={sample.dns_values} ttls={sample.dns_ttls} />
      <DnsRecordTable zone={sample.dns_zone} names={sample.dns_names} kinds={sample.dns_kinds} values={sample.dns_values} ttls={sample.dns_ttls} variant="sheet" />
    </View>
  );
}
