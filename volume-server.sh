#!/bin/sh

set -e

export VOLUME=${1:-/tmp/volume1/}
export PORT=${PORT:-42001}

mkdir -p "$VOLUME/tmp"
chmod 777 "$VOLUME"

CONF=$(mktemp)
echo "
daemon off; # docker
worker_processes auto;
error_log /dev/stderr;
pid $VOLUME/nginx.pid;

events {
  multi_accept on;
  accept_mutex off;
  worker_connections 4096;
}

http {
  sendfile on;
  sendfile_max_chunk 1024k;
  tcp_nopush on;
  tcp_nodelay on;
  open_file_cache off;
  types_hash_max_size 2048;
  server_tokens off;
  default_type application/octet-stream;
  error_log /dev/stderr error; # docker

  server {
    listen $PORT default_server backlog=4096;
    location / {
      root $VOLUME;
      disable_symlinks off;

      client_body_temp_path $VOLUME/body_temp;
      client_max_body_size 0;

      dav_methods PUT DELETE;
      dav_access group:rw all:r;
      create_full_put_path on;

      autoindex on;
      autoindex_format json;
    }
  }
}
" > $CONF
echo "Start nginx volume server on port: $PORT"
# use exec for docker make sure its pid=1
exec nginx -c "$CONF" -p "$VOLUME/tmp"
