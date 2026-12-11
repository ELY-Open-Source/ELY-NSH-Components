import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0757 UomConverter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0757" } });
  await measure(app, "0757 UomConverter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0757 UOMCONVERTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
