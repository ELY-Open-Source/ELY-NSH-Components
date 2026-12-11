import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1724 RoadsideAssist: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1724" } });
  await measure(app, "1724 RoadsideAssist mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1724 ROADSIDEASSIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
