import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2273 EvacuationMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2273" } });
  await measure(app, "2273 EvacuationMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2273 EVACUATIONMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
