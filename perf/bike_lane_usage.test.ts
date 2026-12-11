import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2478 BikeLaneUsage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2478" } });
  await measure(app, "2478 BikeLaneUsage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2478 BIKELANEUSAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
