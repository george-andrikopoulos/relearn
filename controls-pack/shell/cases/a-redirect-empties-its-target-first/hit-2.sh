#!/usr/bin/env bash
# fixture: whole
# test: leaves-nothing-behind.sh @ sort
cp f g || exit
sort g >f
rm -- g
