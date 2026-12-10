import { View } from "nsh";
import { MotorStatus } from "ely/industry";
import { sample } from "../samples/industry";

/** 2190 MotorStatus: a motor's health at a glance: its state, the current drawn against the rating on a dial, and its temperature, speed and vibration. */
export function Demo() {
  return (
    <View class="gap-6">
      <MotorStatus name="M-7 Agitator" amps={42.5} rated={50} readings={sample.motor_readings} />
      <MotorStatus name="M-9 Fan" amps={0} rated={32} readings={sample.motor_idle} state={3} variant="ink" />
    </View>
  );
}
