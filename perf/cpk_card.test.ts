import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2243 CpkCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2243" } });
  await measure(app, "2243 CpkCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2243 CPKCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
