import { View } from "nsh";
import { RobotVacuum } from "ely/home";

/** 1514 RobotVacuum: the robot vacuum: how much of the floor is done, a lamp while it runs, the suction, and keys to start, pause or send it home. */
export function Demo() {
  return (
    <View class="gap-6">
      <RobotVacuum running progress={35} />
      <RobotVacuum progress={100} variant="segments" />
    </View>
  );
}
