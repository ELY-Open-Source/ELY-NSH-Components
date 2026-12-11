import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1009 AdmissionsPipeline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1009" } });
  await measure(app, "1009 AdmissionsPipeline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1009 ADMISSIONSPIPELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
