import { View } from "nsh";
import { FirewallRules } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1251 FirewallRules: a firewall's rules: a switch between inbound and outbound, those rules as a table of port, source and action, and a row to add a rule. */
export function Demo() {
  return (
    <View class="gap-6">
      <FirewallRules directions={sample.fw_directions} ports={sample.fw_ports} sources={sample.fw_sources} actions={sample.fw_actions} />
      <FirewallRules directions={sample.fw_directions} ports={sample.fw_ports} sources={sample.fw_sources} actions={sample.fw_actions} variant="ledger" />
    </View>
  );
}
