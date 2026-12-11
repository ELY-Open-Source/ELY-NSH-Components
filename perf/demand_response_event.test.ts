import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2314 DemandResponseEvent: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2314" } });
  await measure(app, "2314 DemandResponseEvent mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2314 DEMANDRESPONSEEVENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
