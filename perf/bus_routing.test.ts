import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1300 BusRouting: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1300" } });
  await measure(app, "1300 BusRouting mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1300 BUSROUTING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
