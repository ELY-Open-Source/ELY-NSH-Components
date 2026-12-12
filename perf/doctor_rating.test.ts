import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0852 DoctorRating: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0852" } });
  await measure(app, "0852 DoctorRating theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
