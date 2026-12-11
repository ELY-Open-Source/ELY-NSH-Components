import { View } from "nsh";
import { PedestrianCount } from "ely/gov";

/** 2479 PedestrianCount: people crossing at a counting point: today's count, a trace of the last hours, and the peak and average. */
export function Demo() {
  return (
    <View class="gap-6">
      <PedestrianCount place="Market Square" today={18240} counts={[210, 300, 420, 610, 580, 390, 260, 310]} facts={["12:15", "190 per 15 min"]} />
      <PedestrianCount place="Station Bridge" today={9312} counts={[510, 640, 300, 180, 160, 220, 480, 700]} facts={["08:30", "120 per 15 min"]} variant="ink" />
    </View>
  );
}
