import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2448 UtilityNetwork: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2448" } });
  await measure(app, "2448 UtilityNetwork mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2448 UTILITYNETWORK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
