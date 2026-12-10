import { View } from "nsh";
import { WallPanelView } from "ely/home";
import { sample } from "../samples/home";

/** 1537 WallPanelView: the wall tablet by the door: the clock, the home's readings, and the scene keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <WallPanelView time={25200} values={sample.wall_values} scenes={sample.scenes} />
      <WallPanelView time={68400} values={sample.wall_values} scenes={sample.scenes} variant="lcd" />
    </View>
  );
}
