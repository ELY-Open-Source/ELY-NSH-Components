import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2118 StatAllocation: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2118" } });
  await measure(app, "2118 StatAllocation mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2118 STATALLOCATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
