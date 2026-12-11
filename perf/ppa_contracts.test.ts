import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2363 PpaContracts: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2363" } });
  await measure(app, "2363 PpaContracts mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2363 PPACONTRACTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
