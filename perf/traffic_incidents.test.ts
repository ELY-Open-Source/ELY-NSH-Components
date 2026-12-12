import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1641 TrafficIncidents: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1641" } });
  await measure(app, "1641 TrafficIncidents theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
