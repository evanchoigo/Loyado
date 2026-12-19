use crate::models::Port80Status;
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

const ANCHOR_NAME: &str = "com.loyado.proxy";
const ANCHOR_PATH: &str = "/etc/pf.anchors/com.loyado.proxy";
const PF_CONF_PATH: &str = "/etc/pf.conf";
const LAUNCH_DAEMON_PATH: &str = "/Library/LaunchDaemons/com.loyado.pf.plist";

pub fn build_install_script(proxy_port: u16) -> String {
    format!(
        r#"set -euo pipefail

# 1. Remove any legacy pre-rename anchor/daemon and write Loyado pf rules (80 -> {proxy_port})
rm -f /etc/pf.anchors/com.shelvane.proxy /Library/LaunchDaemons/com.shelvane.pf.plist \
      /etc/pf.anchors/com.shelva.proxy /Library/LaunchDaemons/com.shelva.pf.plist
cat <<'EOF' > {ANCHOR_PATH}
rdr pass on lo0 inet proto tcp from any to 127.0.0.1 port 80 -> 127.0.0.1 port {proxy_port}
rdr pass on lo0 inet6 proto tcp from any to ::1 port 80 -> ::1 port {proxy_port}
EOF
chmod 644 {ANCHOR_PATH}

# 2. Safely register anchor in /etc/pf.conf preserving macOS pf section ordering
cp {PF_CONF_PATH} /etc/pf.conf.loyado.bak
grep -Ev '({ANCHOR_NAME}|com\.shelvane\.proxy|com\.shelva\.proxy)' {PF_CONF_PATH} > /tmp/pf.conf.loyado.tmp

awk '
  {{ print }}
  /^rdr-anchor "com\.apple\/\*"/ && !added_rdr {{
    print "rdr-anchor \"{ANCHOR_NAME}\""
    added_rdr = 1
  }}
  END {{
    if (!added_rdr) {{
      print "rdr-anchor \"{ANCHOR_NAME}\""
    }}
    print "load anchor \"{ANCHOR_NAME}\" from \"{ANCHOR_PATH}\""
  }}
' /tmp/pf.conf.loyado.tmp > /tmp/pf.conf.loyado.new

# Validate before replacing /etc/pf.conf
if ! /sbin/pfctl -nf /tmp/pf.conf.loyado.new; then
  rm -f /tmp/pf.conf.loyado.tmp /tmp/pf.conf.loyado.new
  exit 1
fi

mv /tmp/pf.conf.loyado.new {PF_CONF_PATH}
chmod 644 {PF_CONF_PATH}
rm -f /tmp/pf.conf.loyado.tmp

# 3. Install LaunchDaemon so port 80 forwarding persists across reboots
cat <<'EOF' > {LAUNCH_DAEMON_PATH}
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>com.loyado.pf</string>
  <key>ProgramArguments</key>
  <array>
    <string>/sbin/pfctl</string>
    <string>-Ef</string>
    <string>/etc/pf.conf</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
</dict>
</plist>
EOF
chown root:wheel {LAUNCH_DAEMON_PATH}
chmod 644 {LAUNCH_DAEMON_PATH}

# 4. Reload pf rules immediately
/sbin/pfctl -Ef {PF_CONF_PATH} 2>/dev/null || /sbin/pfctl -f {PF_CONF_PATH}
"#
    )
}

pub fn build_uninstall_script() -> String {
    format!(
        r#"set -euo pipefail

rm -f {ANCHOR_PATH} /etc/pf.anchors/com.shelvane.proxy /etc/pf.anchors/com.shelva.proxy
rm -f {LAUNCH_DAEMON_PATH} /Library/LaunchDaemons/com.shelvane.pf.plist /Library/LaunchDaemons/com.shelva.pf.plist

if [ -f {PF_CONF_PATH} ]; then
  grep -Ev '({ANCHOR_NAME}|com\.shelvane\.proxy|com\.shelva\.proxy)' {PF_CONF_PATH} > /tmp/pf.conf.loyado.clean
  if /sbin/pfctl -nf /tmp/pf.conf.loyado.clean; then
    mv /tmp/pf.conf.loyado.clean {PF_CONF_PATH}
    chmod 644 {PF_CONF_PATH}
    /sbin/pfctl -f {PF_CONF_PATH} 2>/dev/null || true
  else
    rm -f /tmp/pf.conf.loyado.clean
    exit 1
  fi
fi
"#
    )
}

/// Verify end-to-end without root whether 127.0.0.1:80 forwards to Loyado's live proxy.
pub fn probe_port80_forwarding() -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], 80));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(250)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(300)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));

    let req = "GET /__loyado_health HTTP/1.1\r\nHost: health.loyado.localhost\r\nX-Loyado-Health: 1\r\nConnection: close\r\n\r\n";
    if stream.write_all(req.as_bytes()).is_err() {
        return false;
    }

    let mut resp = String::new();
    let _ = stream.read_to_string(&mut resp);
    resp.contains("loyado-ok")
}

pub fn check_port80_status(proxy_port: u16) -> Port80Status {
    let anchor_content = fs::read_to_string(ANCHOR_PATH).unwrap_or_default();
    let expected_port_token = format!("port {proxy_port}");
    let anchor_installed =
        Path::new(ANCHOR_PATH).exists() && anchor_content.contains(&expected_port_token);

    let pf_conf = fs::read_to_string(PF_CONF_PATH).unwrap_or_default();
    let pf_conf_configured = pf_conf.contains(ANCHOR_NAME);
    let launch_daemon_installed = Path::new(LAUNCH_DAEMON_PATH).exists();

    let live_ok = probe_port80_forwarding();

    Port80Status {
        enabled: live_ok,
        anchor_installed,
        pf_conf_configured,
        launch_daemon_installed,
        proxy_port,
        active_rules: anchor_content.trim().to_string(),
        install_script: build_install_script(proxy_port),
        uninstall_script: build_uninstall_script(),
    }
}

fn run_privileged_script(script: &str) -> Result<(), String> {
    let tmp_script = std::env::temp_dir().join(format!(
        "loyado-pf-{}.sh",
        std::process::id()
    ));
    fs::write(&tmp_script, script).map_err(|e| format!("写入临时脚本失败: {e}"))?;

    let script_path_str = tmp_script.to_string_lossy().to_string();
    let escaped_path = script_path_str.replace('\\', "\\\\").replace('"', "\\\"");
    let applescript = format!(
        r#"do shell script "/bin/bash \"{}\"" with administrator privileges"#,
        escaped_path
    );

    let output = Command::new("osascript")
        .args(["-e", &applescript])
        .output()
        .map_err(|e| format!("调用 macOS 授权弹窗失败: {e}"))?;

    let _ = fs::remove_file(&tmp_script);

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if stderr.contains("-128") || stderr.to_lowercase().contains("user canceled") {
            return Err("已取消管理员授权".to_string());
        }
        return Err(if stderr.is_empty() {
            "配置 pf 规则失败".to_string()
        } else {
            format!("配置 pf 规则失败: {stderr}")
        });
    }

    Ok(())
}

pub fn enable_port80_forwarding(proxy_port: u16) -> Result<Port80Status, String> {
    let script = build_install_script(proxy_port);
    run_privileged_script(&script)?;
    Ok(check_port80_status(proxy_port))
}

pub fn disable_port80_forwarding(proxy_port: u16) -> Result<Port80Status, String> {
    let script = build_uninstall_script();
    run_privileged_script(&script)?;
    Ok(check_port80_status(proxy_port))
}
