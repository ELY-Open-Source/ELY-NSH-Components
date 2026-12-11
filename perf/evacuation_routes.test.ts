import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2455 EvacuationRoutes: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2455" } });
  await measure(app, "2455 EvacuationRoutes mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2455 EVACUATIONROUTES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
