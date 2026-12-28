# minikv

### Start volume servers

```sh
PORT=42001 ./volume-server /tmp/volume1/ &
PORT=42002 ./volume-server /tmp/volume2/ &
PORT=42003 ./volume-server /tmp/volume3/ &
```

### Test
```sh
cargo test
```
