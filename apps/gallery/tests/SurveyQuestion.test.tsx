import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("SurveyQuestion", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "SurveyQuestion" } } });
    await app.waitFor("role:header[How did the take feel?]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("SurveyQuestion"));
    await app.waitFor("role:header[Probe question]");
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:survey=Low");
    await app.press("role:radio[High]");
    await app.waitFor("text:survey=High");
  });

  test("the multiple look takes several answers", async () => {
    const app = await open("./forms.tsx", opts("SurveyMultiple"));
    await app.press("role:checkbox[X]");
    await app.press("role:checkbox[Y]");
    await app.waitFor("text:many=X,Y");
  });
});
