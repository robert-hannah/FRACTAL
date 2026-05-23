For all binaries inside this folder

rsync -avh --progress ~/Desktop/Projects/FRACTAL/ACT3/releases/ p1_admin@pantheon1:/home/p1_admin/FRACTAL/MonteCarlo/Binaries/

And then

python3 /home/p1_admin/FRACTAL/k3s/backtest_parameter_sweep.py --completions 500
