import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2062 RealtimeTraffic: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2062" } });
  await measure(app, "2062 RealtimeTraffic mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2062 REALTIMETRAFFIC");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
