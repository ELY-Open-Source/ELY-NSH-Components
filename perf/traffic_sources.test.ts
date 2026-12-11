import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2024 TrafficSources: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2024" } });
  await measure(app, "2024 TrafficSources mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2024 TRAFFICSOURCES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
