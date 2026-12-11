import { View } from "nsh";
import { ConnectorCard } from "ely/ai";
import { sample } from "../samples/ai";

/** 2568 ConnectorCard: one connector: its name and what it reaches, whether it is connected, the scopes it may use to tick, and a key to connect or disconnect. */
export function Demo() {
  return (
    <View class="gap-6">
      <ConnectorCard name={sample.conn_name} about={sample.conn_about} connected scopes={sample.conn_scopes} granted={sample.conn_granted} />
      <ConnectorCard name={sample.conn_name_2} about={sample.conn_about_2} scopes={sample.conn_scopes} variant="rail" />
    </View>
  );
}
