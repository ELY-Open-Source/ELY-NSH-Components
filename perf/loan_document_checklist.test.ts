import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0569 LoanDocumentChecklist: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0569" } });
  await measure(app, "0569 LoanDocumentChecklist mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0569 LOANDOCUMENTCHECKLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
