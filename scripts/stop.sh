#!/bin/bash

pkill -f production-tool
pkill -f pt-backend
pkill -f "vite"
docker stop pt-db

wait
stty sane
