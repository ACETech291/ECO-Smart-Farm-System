# ECOFarm-Iot (`ecofarm-iot`)

Crate quản lý worker MQTT (`rumqttc`) kết nối Mosquitto LAN, parser telemetry cảm biến, điều khiển relay, cùng thư mục firmware & cấu hình Mosquitto.

## Cấu trúc

- `src/`: MQTT client (`rumqttc`), telemetry parser & relay controller.
- `firmware/`: Mã nguồn firmware thiết bị (ESP32 / cảm biến / bộ điều khiển).
- `mosquitto/`: File cấu hình Eclipse Mosquitto 2 (`mosquitto.conf`, auth).
