import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0502 IbanValidator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0502" } });
  await measure(app, "0502 IbanValidator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0502 IBANVALIDATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
