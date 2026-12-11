import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2364 RecCertificates: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2364" } });
  await measure(app, "2364 RecCertificates mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2364 RECCERTIFICATES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
