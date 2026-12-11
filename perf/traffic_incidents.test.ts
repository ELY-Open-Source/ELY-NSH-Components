import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1641 TrafficIncidents: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1641" } });
  await measure(app, "1641 TrafficIncidents mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1641 TRAFFICINCIDENTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
