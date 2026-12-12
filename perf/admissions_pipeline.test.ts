import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1009 AdmissionsPipeline: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1009" } });
  await measure(app, "1009 AdmissionsPipeline theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
