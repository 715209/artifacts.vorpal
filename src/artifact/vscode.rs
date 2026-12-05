use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Vscode;

impl Vscode {
    pub fn new() -> Self {
        Self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let name = "vscode";
        let version = "1.149.0";

        let (source_arch, source_directory) = match context.get_system() {
            Aarch64Linux => ("linux-arm64", "VSCode-linux-arm64"),
            X8664Linux => ("linux-x64", "VSCode-linux-x64"),
            _ => return Err(anyhow::anyhow!("Unsupported system for {name} artifact")),
        };

        let source_path =
            format!("https://update.code.visualstudio.com/{version}/{source_arch}/stable");

        let source = ArtifactSource::new(name, &source_path).build();

        let step_script = formatdoc! {"
            mkdir -pv \"$VORPAL_OUTPUT/bin\" \"$VORPAL_OUTPUT/lib/{name}\"
            cp -pr ./source/{name}/{source_directory}/. \"$VORPAL_OUTPUT/lib/{name}/\"

            cat > \"$VORPAL_OUTPUT/bin/code\" <<'EOF'
            #!/bin/sh
            exec \"$(dirname \"$(readlink -f \"$0\")\")/../lib/{name}/bin/code\" \"$@\"
            EOF

            chmod +x \"$VORPAL_OUTPUT/bin/code\"
            cp \"$VORPAL_OUTPUT/bin/code\" \"$VORPAL_OUTPUT/bin/vscode\"
            test -x \"$VORPAL_OUTPUT/bin/code\"
            test -x \"$VORPAL_OUTPUT/lib/{name}/bin/code\"
            test -x \"$VORPAL_OUTPUT/lib/{name}/code\"",
        };

        let steps = vec![step::shell(context, &[], &[], step_script, &[]).await?];
        let systems = vec![Aarch64Linux, X8664Linux];

        Artifact::new(name, steps, systems)
            .with_aliases(vec![format!("{name}:{version}")])
            .with_sources(vec![source])
            .build(context)
            .await
    }
}
