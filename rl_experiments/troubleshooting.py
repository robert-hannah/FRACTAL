import torch
print(torch.cuda.get_arch_list())
print(torch.version.cuda)
print(torch.cuda.is_available())  # Expect True
print(torch.cuda.get_device_name(0))


