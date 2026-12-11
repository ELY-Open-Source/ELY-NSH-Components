import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1780 RentalAgreement: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1780" } });
  await measure(app, "1780 RentalAgreement mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1780 RENTALAGREEMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
