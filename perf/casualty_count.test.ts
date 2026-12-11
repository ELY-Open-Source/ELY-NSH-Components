import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2461 CasualtyCount: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2461" } });
  await measure(app, "2461 CasualtyCount mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2461 CASUALTYCOUNT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
